use axum::extract::{Path, State};
use axum::Json;

use crate::indexer::AppState;
use crate::models::{BackedCampaign, BackerProfile};

use super::ApiError;

/// `GET /backers/:address` — all campaigns backed by a Stellar address.
pub async fn get_backer(
    State(state): State<AppState>,
    Path(address): Path<String>,
) -> Result<Json<BackerProfile>, ApiError> {
    let store = state.store.read().await;

    let campaigns: Vec<BackedCampaign> = store
        .campaigns
        .values()
        .filter_map(|c| {
            let contributions: Vec<_> = c
                .contributions
                .iter()
                .filter(|contribution| contribution.backer == address)
                .cloned()
                .collect();
            if contributions.is_empty() {
                return None;
            }
            let total_contributed: i128 = contributions
                .iter()
                .filter_map(|c| c.amount.parse::<i128>().ok())
                .sum();
            Some(BackedCampaign {
                campaign_id: c.id.clone(),
                total_contributed: total_contributed.to_string(),
                contributions,
            })
        })
        .collect();

    if campaigns.is_empty() {
        return Err(ApiError::NotFound(format!(
            "no contributions found for address '{address}'"
        )));
    }

    let total_contributed: i128 = campaigns
        .iter()
        .filter_map(|c| c.total_contributed.parse::<i128>().ok())
        .sum();

    Ok(Json(BackerProfile {
        address,
        total_contributed: total_contributed.to_string(),
        campaigns_backed: campaigns.len() as u32,
        campaigns,
    }))
}
