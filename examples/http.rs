use axum::extract::Query;
use axum::http::StatusCode;
use laravel_page_window::{PageLimits, PageQuery};

async fn index(Query(query): Query<PageQuery>) -> Result<String, (StatusCode, String)> {
    let limits = PageLimits::new(20, 100, 10_000)
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
    let window = limits
        .window(query)
        .map_err(|err| (StatusCode::BAD_REQUEST, err.to_string()))?;
    Ok(format!("offset={} limit={}", window.offset, window.limit))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;
    let router = axum::Router::new().route("/", axum::routing::get(index));
    axum::serve(listener, router).await
}
