use axum::{Json, Router};
use axum::routing::{post};
use log::info;
use serde::{Deserialize, Serialize};

pub fn create_router() -> Router {
    let mut router = Router::new();

    router = router.route("/append_entry", post(append_entry_handler));

    router
}

#[derive(Serialize, Deserialize)]
pub struct AppendEntryRequest {}
#[derive(Serialize, Deserialize)]
pub struct AppendEntryResponse {
    pub ok: bool
}
pub async fn append_entry_handler(Json(payload): Json<AppendEntryRequest>) -> Json<AppendEntryResponse> {
    drop(payload);
    info!("append_entry request received");
    Json(AppendEntryResponse {
        ok: true,
    })
}
