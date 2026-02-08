pub mod health;
pub mod meta;
pub mod install;
pub mod thoughts;
pub mod votes;

use axum::Router;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(health::routes())
        .merge(meta::routes())
        .merge(install::routes())
        .merge(thoughts::routes())
        .merge(votes::routes())
}
