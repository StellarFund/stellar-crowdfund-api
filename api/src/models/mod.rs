use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampaignStatus {
    Active,
    Funded,
    Failed,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneStatus {
    Pending,
    Submitted,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub campaign_id: String,
    pub index: u32,
    pub title: String,
    pub description: String,
    /// Stroops, encoded as a decimal string to avoid precision loss in JSON numbers.
    pub amount: String,
    pub status: MilestoneStatus,
    pub proof_uri: Option<String>,
    pub approved_by: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contribution {
    pub campaign_id: String,
    pub backer: String,
    /// Stroops, encoded as a decimal string.
    pub amount: String,
    pub tx_hash: String,
    pub created_at: DateTime<Utc>,
}

/// Summary view returned by `GET /campaigns` (list endpoint).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignSummary {
    pub id: String,
    pub contract_id: String,
    pub creator: String,
    pub title: String,
    pub goal: String,
    pub raised: String,
    pub backer_count: u32,
    pub status: CampaignStatus,
    pub deadline: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Full view returned by `GET /campaigns/:id` (includes milestones).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignDetail {
    #[serde(flatten)]
    pub summary: CampaignSummary,
    pub description: String,
    pub milestones: Vec<Milestone>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackedCampaign {
    pub campaign_id: String,
    pub total_contributed: String,
    pub contributions: Vec<Contribution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackerProfile {
    pub address: String,
    pub total_contributed: String,
    pub campaigns_backed: u32,
    pub campaigns: Vec<BackedCampaign>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformStats {
    pub total_campaigns: u64,
    pub active_campaigns: u64,
    pub completed_campaigns: u64,
    pub failed_campaigns: u64,
    pub total_raised: String,
    pub total_backers: u64,
    pub total_contributions: u64,
}

/// Internal, mutable representation of a campaign held by the indexer.
/// Route handlers project this into `CampaignSummary` / `CampaignDetail`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignRecord {
    pub id: String,
    pub contract_id: String,
    pub creator: String,
    pub title: String,
    pub description: String,
    pub goal: i128,
    pub raised: i128,
    pub status: CampaignStatus,
    pub deadline: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub milestones: Vec<Milestone>,
    pub contributions: Vec<Contribution>,
}

impl CampaignRecord {
    pub fn backer_count(&self) -> u32 {
        let mut addrs: Vec<&str> = self
            .contributions
            .iter()
            .map(|c| c.backer.as_str())
            .collect();
        addrs.sort_unstable();
        addrs.dedup();
        addrs.len() as u32
    }

    pub fn to_summary(&self) -> CampaignSummary {
        CampaignSummary {
            id: self.id.clone(),
            contract_id: self.contract_id.clone(),
            creator: self.creator.clone(),
            title: self.title.clone(),
            goal: self.goal.to_string(),
            raised: self.raised.to_string(),
            backer_count: self.backer_count(),
            status: self.status,
            deadline: self.deadline,
            created_at: self.created_at,
        }
    }

    pub fn to_detail(&self) -> CampaignDetail {
        CampaignDetail {
            summary: self.to_summary(),
            description: self.description.clone(),
            milestones: self.milestones.clone(),
        }
    }
}
