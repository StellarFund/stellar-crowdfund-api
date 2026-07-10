use axum::extract::{Path, State};
use axum::Json;

use crate::indexer::AppState;
use crate::models::{CampaignDetail, CampaignSummary, Contribution};

use super::ApiError;

/// `GET /campaigns` — all campaigns with status, amount raised, and backer count.
pub async fn list_campaigns(State(state): State<AppState>) -> Json<Vec<CampaignSummary>> {
    let store = state.store.read().await;
    let mut campaigns: Vec<CampaignSummary> =
        store.campaigns.values().map(|c| c.to_summary()).collect();
    campaigns.sort_by_key(|c| std::cmp::Reverse(c.created_at));
    Json(campaigns)
}

/// `GET /campaigns/:id` — full campaign detail, including milestones.
pub async fn get_campaign(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<CampaignDetail>, ApiError> {
    let store = state.store.read().await;
    let campaign = store
        .campaigns
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("campaign '{id}' not found")))?;
    Ok(Json(campaign.to_detail()))
}

/// `GET /campaigns/:id/contributions` — all contributions for a campaign.
pub async fn list_contributions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<Contribution>>, ApiError> {
    let store = state.store.read().await;
    let campaign = store
        .campaigns
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("campaign '{id}' not found")))?;
    Ok(Json(campaign.contributions.clone()))
}
