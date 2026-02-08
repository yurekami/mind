pub mod create;
pub mod search;
pub mod get;

use axum::Router;
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(create::routes())
        .merge(search::routes())
        .merge(get::routes())
}
