use axum::{Router, extract::Request, routing::any};
use http_body_util::BodyExt;

async fn handler(req: Request) -> String {
    println!("Method: {}", req.method());
    println!("URI: {}", req.uri());
    println!("Headers:");
    for (key, value) in req.headers() {
        println!("  {}: {}", key, value.to_str().unwrap_or(""));
    }

    println!("Query Parameters:");
    if let Some(query) = req.uri().query() {
        for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
            println!("  {}: {}", key, value);
        }
    }
    let body = req.into_body().collect().await.unwrap().to_bytes();
    let body_str = String::from_utf8_lossy(&body);
    println!("Body: {}", body_str);

    "OK".to_string()
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", any(handler)).fallback(handler);
    let addr = "0.0.0.0:3000";
    println!("Servidor rodando em http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
