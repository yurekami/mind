pub mod upvote;
pub mod downvote;

use axum::Router;
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(upvote::routes())
        .merge(downvote::routes())
}
