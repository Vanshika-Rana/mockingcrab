//! routes.rs — turns HTTP requests into answers.

use crate::db::{self, Data};
use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration, time::Instant};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

/// Shared by every request. Cloning it is cheap: only the Arc pointer is copied.
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<RwLock<Data>>,
    pub delay_ms: u64,
}

/// Build the router: which URL + method goes to which function.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(list_resources))
        .route("/{resource}", get(get_resource).post(create_item))
        .route("/{resource}/{id}", get(get_item).delete(delete_item))
        .layer(middleware::from_fn_with_state(state.clone(), log_and_delay))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

/// A JSON error with a status code, e.g. 404 {"error": "..."}.
fn error(status: StatusCode, message: String) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

/// GET /  -> the list of resource names, so you can see what exists.
async fn list_resources(State(state): State<AppState>) -> Json<Value> {
    let db = state.db.read().await;
    let names: Vec<&String> = db.keys().collect();
    Json(json!({ "resources": names }))
}

/// GET /users  -> the whole list (or the whole object, for things like /profile).
async fn get_resource(State(state): State<AppState>, Path(resource): Path<String>) -> Response {
    let db = state.db.read().await;
    match db.get(&resource) {
        Some(value) => Json(value.clone()).into_response(),
        None => error(StatusCode::NOT_FOUND, format!("no resource called '{resource}'")),
    }
}

/// GET /users/1  -> one item from a list.
async fn get_item(
    State(state): State<AppState>,
    Path((resource, id)): Path<(String, String)>,
) -> Response {
    let db = state.db.read().await;
    let Some(Value::Array(items)) = db.get(&resource) else {
        return error(StatusCode::NOT_FOUND, format!("no list called '{resource}'"));
    };
    match db::find_by_id(items, &id) {
        Some(item) => Json(item.clone()).into_response(),
        None => error(StatusCode::NOT_FOUND, format!("no {resource} with id {id}")),
    }
}

/// POST /users  with a JSON body -> adds it to the list and gives it an id.
async fn create_item(
    State(state): State<AppState>,
    Path(resource): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let Value::Object(mut new_item) = body else {
        return error(StatusCode::BAD_REQUEST, "body must be a JSON object".to_string());
    };

    let mut db = state.db.write().await;
    let Some(Value::Array(items)) = db.get_mut(&resource) else {
        return error(StatusCode::NOT_FOUND, format!("no list called '{resource}'"));
    };

    if !new_item.contains_key("id") {
        new_item.insert("id".to_string(), json!(db::next_id(items)));
    }
    let new_item = Value::Object(new_item);
    items.push(new_item.clone());
    (StatusCode::CREATED, Json(new_item)).into_response()
}

/// DELETE /users/1  -> removes it. 204 means "done, nothing to send back".
async fn delete_item(
    State(state): State<AppState>,
    Path((resource, id)): Path<(String, String)>,
) -> Response {
    let mut db = state.db.write().await;
    let Some(Value::Array(items)) = db.get_mut(&resource) else {
        return error(StatusCode::NOT_FOUND, format!("no list called '{resource}'"));
    };
    match db::position_of(items, &id) {
        Some(index) => {
            items.remove(index);
            StatusCode::NO_CONTENT.into_response()
        }
        None => error(StatusCode::NOT_FOUND, format!("no {resource} with id {id}")),
    }
}

/// Runs around every request: waits (if --delay was given), then prints one log line.
async fn log_and_delay(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let started = Instant::now();

    if state.delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(state.delay_ms)).await;
    }
    let response = next.run(req).await;

    println!(
        "  {:<6} {:<20} {}  {}ms",
        method,
        path,
        response.status().as_u16(),
        started.elapsed().as_millis()
    );
    response
}