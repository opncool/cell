use std::future::Future;

use wasip3::http::types::{
    ErrorCode, Fields, Method as WasiMethod, Request as WasiRequest, Response as WasiResponse,
    Scheme as WasiScheme,
};
use wasip3::{wit_bindgen, wit_future, wit_stream};

use crate::response::Body;
use crate::{Headers, IntoResponse, Method, Request};

const STREAM_HEADER: &str = "x-cell-stream";

pub async fn handle_incoming_p3<F, Fut, R>(
    request: WasiRequest,
    handler: F,
) -> Result<WasiResponse, ErrorCode>
where
    F: FnOnce(Request) -> Fut,
    Fut: Future<Output = R>,
    R: IntoResponse,
{
    let req = convert_incoming_request(request).await;
    let resp = handler(req).await.into_response();

    let fields = Fields::new();
    for (name, value) in resp.headers().entries() {
        if !name.eq_ignore_ascii_case(STREAM_HEADER) {
            let _ = fields.append(name, value);
        }
    }

    let status = resp.status();
    let (response, _tx_result) = match resp.body {
        Body::Forwarded { upstream } => {
            fields.append(STREAM_HEADER, b"1").map_err(|_| {
                ErrorCode::InternalError(Some("failed to mark streaming response".to_owned()))
            })?;
            // WASI headers are immutable. Reuse the original stream and its
            // completion future so the host can pass the body through directly.
            let (_result_tx, result_rx) = wit_future::new(|| Ok(()));
            let (stream, trailers) = WasiResponse::consume_body(upstream, result_rx);
            WasiResponse::new(fields, Some(stream), trailers)
        }
        Body::Buffered(body) => {
            let (trailers_tx, trailers_rx) = wit_future::new(|| Ok(None));
            if body.is_empty() {
                WasiResponse::new(fields, None, trailers_rx)
            } else {
                let (mut body_tx, body_rx) = wit_stream::new();
                let pair = WasiResponse::new(fields, Some(body_rx), trailers_rx);
                wit_bindgen::spawn_local(async move {
                    // A disconnect can leave unwritten bytes.
                    let _ = body_tx.write_all(body).await;
                    drop(body_tx);
                    drop(trailers_tx);
                });
                pair
            }
        }
    };
    response
        .set_status_code(status)
        .map_err(|()| ErrorCode::InternalError(Some("invalid status code".to_owned())))?;

    Ok(response)
}

async fn convert_incoming_request(request: WasiRequest) -> Request {
    let method = match request.get_method() {
        WasiMethod::Get => Method::Get,
        WasiMethod::Head => Method::Head,
        WasiMethod::Post => Method::Post,
        WasiMethod::Put => Method::Put,
        WasiMethod::Delete => Method::Delete,
        WasiMethod::Connect => Method::Connect,
        WasiMethod::Options => Method::Options,
        WasiMethod::Trace => Method::Trace,
        WasiMethod::Patch => Method::Patch,
        WasiMethod::Other(other) => Method::Other(other),
    };

    let path_with_query = request
        .get_path_with_query()
        .unwrap_or_else(|| "/".to_owned());

    let scheme = request.get_scheme().map(|scheme| match scheme {
        WasiScheme::Http => "http".to_owned(),
        WasiScheme::Https => "https".to_owned(),
        WasiScheme::Other(other) => other,
    });

    let authority = request.get_authority();
    let headers = Headers::from_entries(request.get_headers().copy_all());

    let (res_tx, res_rx) = wit_future::new(|| Ok(()));
    let (body_stream, trailers_rx) = WasiRequest::consume_body(request, res_rx);
    let body = body_stream.collect().await;
    let _ = trailers_rx.await;
    drop(res_tx);

    Request::new(method, path_with_query, scheme, authority, headers, body)
}
