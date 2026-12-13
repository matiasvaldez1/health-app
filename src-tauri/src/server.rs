use axum::{
    body::Body,
    extract::Request,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Extension, Router,
};
use include_dir::{include_dir, Dir};
use tower_http::cors::CorsLayer;

use crate::db::DbPool;
use crate::handlers;

static BUILD_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../build");

fn api_routes() -> Router {
    Router::new()
        .route("/menus/:monday", get(handlers::get_menu))
        .route("/menus", post(handlers::save_menu))
        .route("/plan", get(handlers::list_plan).post(handlers::save_plan))
        .route("/plan/:kind/:date", delete(handlers::delete_plan))
        .route("/weight", get(handlers::list_weights).post(handlers::create_weight))
        .route("/weight/:id", delete(handlers::delete_weight).put(handlers::update_weight))
        .route("/meditation", get(handlers::list_meditations).post(handlers::create_meditation))
        .route("/meditation/:id", delete(handlers::delete_meditation).put(handlers::update_meditation))
        .route("/feelings", get(handlers::list_feelings).post(handlers::create_feeling))
        .route("/feelings/:id", delete(handlers::delete_feeling).put(handlers::update_feeling))
        .route("/export", get(handlers::export_data))
        .route("/tips/latest", get(handlers::get_latest_tip))
        .route("/tips/generate", post(handlers::generate_tips))
        .route("/tips/stale", get(handlers::check_tips_stale))
        .route("/settings", get(handlers::get_settings).post(handlers::save_settings))
}

async fn serve_static(req: Request) -> Response {
    let path = req.uri().path().trim_start_matches('/');

    // Try exact file match first
    if let Some(file) = BUILD_DIR.get_file(path) {
        let mime = mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string();
        return Response::builder()
            .header(header::CONTENT_TYPE, mime)
            .body(Body::from(file.contents().to_vec()))
            .unwrap();
    }

    // For SPA routing: serve index.html for any non-file path
    if let Some(file) = BUILD_DIR.get_file("index.html") {
        return Response::builder()
            .header(header::CONTENT_TYPE, "text/html")
            .body(Body::from(file.contents().to_vec()))
            .unwrap();
    }

    (StatusCode::NOT_FOUND, "Not found").into_response()
}

pub async fn start_server(pool: DbPool, preferred_port: u16) {
    let app = Router::new()
        .nest("/api", api_routes())
        .fallback(serve_static)
        .layer(CorsLayer::permissive().allow_origin([
            "http://localhost:5173".parse().unwrap(),
            "http://127.0.0.1:5173".parse().unwrap(),
        ]))
        .layer(Extension(pool));

    let mut bound: Option<(tokio::net::TcpListener, u16)> = None;
    for port in preferred_port..preferred_port.saturating_add(8) {
        let addr = format!("127.0.0.1:{}", port);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(listener) => {
                eprintln!("HTTP server listening on http://{}", addr);
                bound = Some((listener, port));
                break;
            }
            Err(e) => eprintln!("Port {} unavailable ({}), trying next.", port, e),
        }
    }

    let Some((listener, _port)) = bound else {
        eprintln!(
            "WARNING: no available port in {}..{}. Browser access to the API is disabled this session.",
            preferred_port,
            preferred_port.saturating_add(8)
        );
        return;
    };

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("HTTP server error: {}", e);
    }
}
