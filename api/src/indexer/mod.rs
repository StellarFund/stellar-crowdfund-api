//! Polls Horizon for transactions touching the StellarFund registry contract
//! (and any campaign contracts it has deployed), decodes the Soroban events
//! emitted by those transactions, and keeps an in-memory snapshot of
//! campaign state up to date.
//!
//! v1 intentionally has no database: the whole platform state is rebuilt by
//! replaying events, so an in-memory store is enough and keeps the
//! deployment story simple. If/when the API needs to survive restarts
//! without a full re-sync, swap `Store` for a persisted equivalent.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use stellar_xdr::curr::{
    AccountId, ContractEventBody, Limits, PublicKey, ReadXdr, ScAddress, ScVal, TransactionMeta,
};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use crate::models::{CampaignRecord, CampaignStatus, Contribution, Milestone, MilestoneStatus};

#[derive(Debug, Clone)]
pub struct Config {
    pub horizon_url: String,
    pub registry_contract_id: String,
    pub poll_interval: Duration,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            horizon_url: std::env::var("HORIZON_URL")
                .unwrap_or_else(|_| "https://horizon-testnet.stellar.org".to_string()),
            registry_contract_id: std::env::var("REGISTRY_CONTRACT_ID").unwrap_or_default(),
            poll_interval: Duration::from_secs(
                std::env::var("POLL_INTERVAL_SECS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(10),
            ),
        }
    }
}

#[derive(Debug, Default)]
pub struct Store {
    pub campaigns: HashMap<String, CampaignRecord>,
    /// Contract addresses the indexer inspects events from: the registry
    /// itself plus every campaign contract the registry has deployed.
    watched_contracts: HashSet<String>,
    cursor: String,
}

impl Store {
    pub fn total_raised(&self) -> i128 {
        self.campaigns.values().map(|c| c.raised).sum()
    }

    pub fn total_backers(&self) -> u64 {
        let mut addrs: HashSet<&str> = HashSet::new();
        for c in self.campaigns.values() {
            for contribution in &c.contributions {
                addrs.insert(contribution.backer.as_str());
            }
        }
        addrs.len() as u64
    }

    pub fn total_contributions(&self) -> u64 {
        self.campaigns
            .values()
            .map(|c| c.contributions.len() as u64)
            .sum()
    }
}

pub type SharedStore = Arc<RwLock<Store>>;

#[derive(Clone)]
pub struct AppState {
    pub store: SharedStore,
    pub http: reqwest::Client,
    pub config: Arc<Config>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let mut watched = HashSet::new();
        if !config.registry_contract_id.is_empty() {
            watched.insert(config.registry_contract_id.clone());
        }
        let store = Store {
            watched_contracts: watched,
            ..Default::default()
        };
        Self {
            store: Arc::new(RwLock::new(store)),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()
                .expect("failed to build reqwest client"),
            config: Arc::new(config),
        }
    }
}

/// Spawns the background polling loop. Errors from a single poll are logged
/// and swallowed so a transient Horizon hiccup doesn't take the indexer down.
pub fn spawn(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(state.config.poll_interval);
        loop {
            ticker.tick().await;
            if let Err(err) = poll_once(&state).await {
                warn!(error = %err, "indexer poll failed, will retry next tick");
            }
        }
    })
}

#[derive(Debug, Deserialize)]
struct HorizonPage {
    #[serde(rename = "_embedded")]
    embedded: HorizonEmbedded,
}

#[derive(Debug, Deserialize)]
struct HorizonEmbedded {
    records: Vec<HorizonTransaction>,
}

#[derive(Debug, Deserialize)]
struct HorizonTransaction {
    hash: String,
    paging_token: String,
    successful: bool,
    created_at: DateTime<Utc>,
    result_meta_xdr: String,
}

async fn poll_once(state: &AppState) -> anyhow::Result<()> {
    let cursor = { state.store.read().await.cursor.clone() };
    let cursor = if cursor.is_empty() {
        "now".to_string()
    } else {
        cursor
    };

    let url = format!(
        "{}/transactions",
        state.config.horizon_url.trim_end_matches('/')
    );
    let resp = state
        .http
        .get(&url)
        .query(&[
            ("cursor", cursor.as_str()),
            ("order", "asc"),
            ("limit", "50"),
            ("include_failed", "false"),
        ])
        .header("Accept", "application/json")
        .send()
        .await?
        .error_for_status()?;

    let page: HorizonPage = resp.json().await?;
    if page.embedded.records.is_empty() {
        return Ok(());
    }

    debug!(
        count = page.embedded.records.len(),
        "processing Horizon transactions"
    );

    for tx in &page.embedded.records {
        if !tx.successful {
            continue;
        }
        if let Err(err) = process_transaction(state, tx).await {
            warn!(hash = %tx.hash, error = %err, "failed to process transaction");
        }
    }

    if let Some(last) = page.embedded.records.last() {
        state.store.write().await.cursor = last.paging_token.clone();
    }

    Ok(())
}

async fn process_transaction(state: &AppState, tx: &HorizonTransaction) -> anyhow::Result<()> {
    let meta = TransactionMeta::from_xdr_base64(&tx.result_meta_xdr, Limits::none())?;

    let soroban_events = match &meta {
        TransactionMeta::V3(v3) => v3.soroban_meta.as_ref().map(|m| m.events.as_slice()),
        _ => None,
    };
    let Some(events) = soroban_events else {
        return Ok(());
    };

    for event in events {
        let Some(contract_id) = &event.contract_id else {
            continue;
        };
        let contract_id = format!("{}", stellar_strkey::Contract(contract_id.0));

        let is_watched = {
            state
                .store
                .read()
                .await
                .watched_contracts
                .contains(&contract_id)
        };
        if !is_watched {
            continue;
        }

        let ContractEventBody::V0(body) = &event.body;
        let topics: Vec<serde_json::Value> = body.topics.iter().map(scval_to_json).collect();
        let Some(event_name) = topics.first().and_then(|v| v.as_str()) else {
            continue;
        };
        let data = scval_to_json(&body.data);

        apply_event(state, &contract_id, event_name, &data, tx).await;
    }

    Ok(())
}

async fn apply_event(
    state: &AppState,
    contract_id: &str,
    event_name: &str,
    data: &serde_json::Value,
    tx: &HorizonTransaction,
) {
    let mut store = state.store.write().await;

    match event_name {
        "campaign_created" => {
            let (Some(campaign_id), Some(campaign_contract_id), Some(creator), Some(title)) = (
                str_field(data, "campaign_id"),
                str_field(data, "contract_id"),
                str_field(data, "creator"),
                str_field(data, "title"),
            ) else {
                warn!(?data, "campaign_created event missing required fields");
                return;
            };
            let goal = i128_field(data, "goal").unwrap_or(0);
            let deadline = u64_field(data, "deadline")
                .and_then(|secs| DateTime::from_timestamp(secs as i64, 0))
                .unwrap_or(tx.created_at);
            let milestones = data
                .get("milestones")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .enumerate()
                        .map(|(i, m)| Milestone {
                            campaign_id: campaign_id.clone(),
                            index: i as u32,
                            title: str_field(m, "title").unwrap_or_default(),
                            description: str_field(m, "description").unwrap_or_default(),
                            amount: i128_field(m, "amount").unwrap_or(0).to_string(),
                            status: MilestoneStatus::Pending,
                            proof_uri: None,
                            approved_by: None,
                            approved_at: None,
                        })
                        .collect()
                })
                .unwrap_or_default();

            store.watched_contracts.insert(campaign_contract_id.clone());
            store.campaigns.insert(
                campaign_id.clone(),
                CampaignRecord {
                    id: campaign_id,
                    contract_id: campaign_contract_id,
                    creator,
                    title,
                    description: str_field(data, "description").unwrap_or_default(),
                    goal,
                    raised: 0,
                    status: CampaignStatus::Active,
                    deadline,
                    created_at: tx.created_at,
                    milestones,
                    contributions: Vec::new(),
                },
            );
            info!(contract_id, "indexed campaign_created");
        }
        "contribution" => {
            let Some(campaign) = find_campaign_by_contract_mut(&mut store, contract_id) else {
                warn!(contract_id, "contribution for unknown campaign contract");
                return;
            };
            let Some(backer) = str_field(data, "backer") else {
                return;
            };
            let amount = i128_field(data, "amount").unwrap_or(0);

            campaign.raised += amount;
            campaign.contributions.push(Contribution {
                campaign_id: campaign.id.clone(),
                backer,
                amount: amount.to_string(),
                tx_hash: tx.hash.clone(),
                created_at: tx.created_at,
            });
            if campaign.raised >= campaign.goal && campaign.status == CampaignStatus::Active {
                campaign.status = CampaignStatus::Funded;
            }
        }
        "milestone_submitted" => {
            let Some(campaign) = find_campaign_by_contract_mut(&mut store, contract_id) else {
                warn!(
                    contract_id,
                    "milestone_submitted for unknown campaign contract"
                );
                return;
            };
            let Some(index) = u64_field(data, "milestone_index") else {
                return;
            };
            let index = index as u32;

            if let Some(m) = campaign.milestones.iter_mut().find(|m| m.index == index) {
                m.status = MilestoneStatus::Submitted;
                m.proof_uri = str_field(data, "proof_uri");
            } else {
                warn!(
                    contract_id,
                    index, "milestone_submitted for unknown milestone index"
                );
            }
        }
        "milestone_approved" => {
            let Some(campaign) = find_campaign_by_contract_mut(&mut store, contract_id) else {
                warn!(
                    contract_id,
                    "milestone_approved for unknown campaign contract"
                );
                return;
            };
            let Some(index) = u64_field(data, "milestone_index") else {
                return;
            };
            let index = index as u32;

            if let Some(m) = campaign.milestones.iter_mut().find(|m| m.index == index) {
                m.status = MilestoneStatus::Approved;
                m.approved_by = str_field(data, "approved_by");
                m.approved_at = Some(tx.created_at);
            } else {
                warn!(
                    contract_id,
                    index, "milestone_approved for unknown milestone index"
                );
            }

            let all_approved = !campaign.milestones.is_empty()
                && campaign
                    .milestones
                    .iter()
                    .all(|m| m.status == MilestoneStatus::Approved);
            if all_approved {
                campaign.status = CampaignStatus::Completed;
            }
        }
        "milestone_rejected" => {
            let Some(campaign) = find_campaign_by_contract_mut(&mut store, contract_id) else {
                warn!(
                    contract_id,
                    "milestone_rejected for unknown campaign contract"
                );
                return;
            };
            let Some(index) = u64_field(data, "milestone_index") else {
                return;
            };
            let index = index as u32;

            if let Some(m) = campaign.milestones.iter_mut().find(|m| m.index == index) {
                m.status = MilestoneStatus::Rejected;
            }
            campaign.status = CampaignStatus::Failed;
        }
        "refund" => {
            let Some(campaign) = find_campaign_by_contract_mut(&mut store, contract_id) else {
                warn!(contract_id, "refund for unknown campaign contract");
                return;
            };
            let amount = i128_field(data, "amount").unwrap_or(0);
            campaign.raised -= amount;
            campaign.status = CampaignStatus::Failed;
        }
        other => {
            debug!(event = other, contract_id, "ignoring unrecognized event");
        }
    }
}

fn find_campaign_by_contract_mut<'a>(
    store: &'a mut Store,
    contract_id: &str,
) -> Option<&'a mut CampaignRecord> {
    store
        .campaigns
        .values_mut()
        .find(|c| c.contract_id == contract_id)
}

fn str_field(data: &serde_json::Value, key: &str) -> Option<String> {
    data.get(key)?.as_str().map(|s| s.to_string())
}

fn i128_field(data: &serde_json::Value, key: &str) -> Option<i128> {
    data.get(key)?.as_str()?.parse().ok()
}

fn u64_field(data: &serde_json::Value, key: &str) -> Option<u64> {
    match data.get(key)? {
        serde_json::Value::Number(n) => n.as_u64(),
        serde_json::Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

/// Converts a decoded `ScVal` into plain JSON. Integers wider than 53 bits
/// (i64/u64/i128/u128) are encoded as decimal strings to avoid precision
/// loss; everything else maps onto its natural JSON shape.
fn scval_to_json(val: &ScVal) -> serde_json::Value {
    use serde_json::Value;

    match val {
        ScVal::Bool(b) => Value::Bool(*b),
        ScVal::Void => Value::Null,
        ScVal::U32(n) => Value::from(*n),
        ScVal::I32(n) => Value::from(*n),
        ScVal::U64(n) => Value::String(n.to_string()),
        ScVal::I64(n) => Value::String(n.to_string()),
        ScVal::Timepoint(t) => Value::String(t.0.to_string()),
        ScVal::Duration(d) => Value::String(d.0.to_string()),
        ScVal::U128(parts) => {
            Value::String((((parts.hi as u128) << 64) | parts.lo as u128).to_string())
        }
        ScVal::I128(parts) => {
            Value::String((((parts.hi as i128) << 64) | parts.lo as i128).to_string())
        }
        ScVal::U256(_) | ScVal::I256(_) => Value::Null,
        ScVal::Bytes(bytes) => Value::String(hex::encode(bytes.as_slice())),
        ScVal::String(s) => Value::String(s.to_string()),
        ScVal::Symbol(s) => Value::String(s.to_string()),
        ScVal::Vec(Some(items)) => Value::Array(items.iter().map(scval_to_json).collect()),
        ScVal::Vec(None) => Value::Array(vec![]),
        ScVal::Map(Some(entries)) => {
            let mut map = serde_json::Map::new();
            for entry in entries.iter() {
                let key = scval_to_json(&entry.key);
                let key = key
                    .as_str()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| key.to_string());
                map.insert(key, scval_to_json(&entry.val));
            }
            Value::Object(map)
        }
        ScVal::Map(None) => Value::Object(serde_json::Map::new()),
        ScVal::Address(addr) => Value::String(sc_address_to_string(addr)),
        _ => Value::Null,
    }
}

fn sc_address_to_string(addr: &ScAddress) -> String {
    match addr {
        ScAddress::Account(AccountId(PublicKey::PublicKeyTypeEd25519(key))) => {
            format!("{}", stellar_strkey::ed25519::PublicKey(key.0))
        }
        ScAddress::Contract(hash) => format!("{}", stellar_strkey::Contract(hash.0)),
    }
}

mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
