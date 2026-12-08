# Laravel Page Window

Bound the page size and database offset before running a list query. The input type works with Axum's query extractor in a Laravel Rust handler.

## Install

```sh
cargo add --git https://github.com/byteminus/laravel-page-window --tag v1.0.0
```

## Handler example

```rust
use axum::extract::Query;
use axum::http::StatusCode;
use laravel_page_window::{PageLimits, PageQuery};

async fn index(Query(query): Query<PageQuery>) -> Result<String, (StatusCode, String)> {
    let limits = PageLimits::new(20, 100, 10_000)
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
    let window = limits.window(query)
        .map_err(|err| (StatusCode::BAD_REQUEST, err.to_string()))?;
    Ok(format!("offset={} limit={}", window.offset, window.limit))
}
```

Register the handler on a GET route. When loading rows, apply the window after a stable sort that includes a unique tie-breaker. The first page is 1. Missing parameters use page 1 and the configured default size. Invalid parameters and excessive offsets produce an error. Use cursor pagination when clients need to navigate beyond the maximum offset.

Run the example with `cargo run --example http`, then request
`http://127.0.0.1:3000/?page=3&per_page=15`. The response is
`offset=30 limit=15`.


See the package documentation for Laravel Rust integration. This release documents compatibility with the Laravel Rust 0.2 API.
