use zt_mock::{router, shared};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port: u16 = std::env::var("MOCK_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(9000);

    let app = router(shared());
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;

    println!("zt-mock listening on http://127.0.0.1:{port}");
    println!("  token: any non-empty value, except the literal \"invalid\"");
    println!("  faults: header `X-Mock-Fault: 401|403|404|429|500` on the next request");
    println!("  reset:  POST /__mock__/reset");

    axum::serve(listener, app).await?;
    Ok(())
}
