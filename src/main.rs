use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Request, Response, body::Incoming};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use tokio::net::TcpListener;

async fn handle(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let version = req.version();
    let headers = req.headers().clone();

    let body_bytes = req.into_body().collect().await?.to_bytes();

    let mut echo = format!("{} {} {:?}\n", method, uri, version);
    for (name, value) in &headers {
        echo.push_str(&format!("{}: {}\n", name, value.to_str().unwrap_or("<binary>")));
    }
    if !body_bytes.is_empty() {
        echo.push('\n');
        match std::str::from_utf8(&body_bytes) {
            Ok(text) => echo.push_str(text),
            Err(_) => echo.push_str(&format!("<{} bytes of binary body>", body_bytes.len())),
        }
    }

    print!("{}\n---\n", echo);

    Ok(Response::new(Full::new(Bytes::from(echo))))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| {
            eprintln!("Usage: httptpp <port>");
            std::process::exit(1);
        });

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await.expect("failed to bind");
    println!("Listening on http://0.0.0.0:{port}");

    loop {
        let (stream, peer) = listener.accept().await.expect("accept failed");
        println!("=== {} ===", peer);
        let io = TokioIo::new(stream);
        tokio::spawn(async move {
            if let Err(e) = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, hyper::service::service_fn(handle))
                .await
            {
                eprintln!("connection error: {e}");
            }
        });
    }
}
