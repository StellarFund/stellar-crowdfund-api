use axum::extract::{Path, State};
use axum::Json;

use crate::indexer::AppState;
use crate::models::Milestone;

use super::ApiError;

/// `GET /campaigns/:id/milestones` — all milestones for a campaign, in order.
pub async fn list_milestones(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<Milestone>>, ApiError> {
    let store = state.store.read().await;
    let campaign = store
        .campaigns
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("campaign '{id}' not found")))?;

    let mut milestones = campaign.milestones.clone();
    milestones.sort_by_key(|m| m.index);
    Ok(Json(milestones))
}
