use axum::extract::State;
use axum::Json;

use crate::indexer::AppState;
use crate::models::{CampaignStatus, PlatformStats};

/// `GET /stats` — platform-wide totals: campaigns, amount raised, backers.
pub async fn get_stats(State(state): State<AppState>) -> Json<PlatformStats> {
    let store = state.store.read().await;

    let total_campaigns = store.campaigns.len() as u64;
    let active_campaigns = store
        .campaigns
        .values()
        .filter(|c| c.status == CampaignStatus::Active)
        .count() as u64;
    let completed_campaigns = store
        .campaigns
        .values()
        .filter(|c| matches!(c.status, CampaignStatus::Completed | CampaignStatus::Funded))
        .count() as u64;
    let failed_campaigns = store
        .campaigns
        .values()
        .filter(|c| c.status == CampaignStatus::Failed)
        .count() as u64;

    Json(PlatformStats {
        total_campaigns,
        active_campaigns,
        completed_campaigns,
        failed_campaigns,
        total_raised: store.total_raised().to_string(),
        total_backers: store.total_backers(),
        total_contributions: store.total_contributions(),
    })
}
