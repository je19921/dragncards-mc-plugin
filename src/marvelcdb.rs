use atoi::atoi;
use serde::{Deserialize, Serialize};

const CARDS_API: &str = "https://marvelcdb.com/api/public/cards/?encounter=1";
#[allow(dead_code)]
const PACKS_API: &str = "https://marvelcdb.com/api/public/packs";

#[derive(Clone, Deserialize)]
#[allow(dead_code)]
pub struct Card {
    pub name: String,
    pub real_name: Option<String>,
    pub subname: Option<String>,
    pub type_code: TypeCode,
    pub faction_code: String,
    pub pack_code: String,
    pub code: String,
    pub position: u32,
    pub set_position: Option<u32>,
    pub card_set_name: Option<String>,
    pub card_set_type_name_code: Option<String>,
    pub traits: Option<String>,
    pub real_traits: Option<String>,
    pub text: Option<String>,
    pub real_text: Option<String>,
    pub quantity: u32,
    pub deck_limit: Option<u32>,
    pub hand_size: Option<u32>,
    pub health: Option<i64>,
    pub base_threat: Option<i64>,
    pub threat: Option<i64>,
    pub boost: Option<i64>,
    pub scheme_acceleration: Option<i64>,
    pub scheme_crisis: Option<i64>,
    pub scheme_amplify: Option<i64>,
    pub scheme_hazard: Option<i64>,
    pub permanent: Option<bool>,
    pub imagesrc: Option<String>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Pack {
    pub name: String,
    pub code: String,
    pub position: u32,
    pub known: u32,
    pub total: u32,
    pub url: String,
    pub id: u32,
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeCode {
    Hero,
    Ally,
    AlterEgo,
    Attachment,
    Environment,
    Event,
    #[serde(rename = "Evidence - Means", alias = "evidence_means")]
    EvidenceMeans,
    #[serde(rename = "Evidence - Motive", alias = "evidence_motive")]
    EvidenceMotive,
    #[serde(rename = "Evidence - Opportunity", alias = "evidence_opportunity")]
    EvidenceOpportunity,
    Leader,
    MainScheme,
    Minion,
    Obligation,
    PlayerSideScheme,
    Resource,
    SideScheme,
    Support,
    Treachery,
    Upgrade,
    Villain,
}

pub async fn get_cards(offline: Option<bool>) -> Result<Vec<Card>, reqwest::Error> {
    if offline.unwrap_or(false) {
        Ok(serde_json::from_str(include_str!("../fixtures/marvelcdb.json")).unwrap())
    } else {
        reqwest::get(CARDS_API).await?.json().await
    }
}

#[allow(dead_code)]
pub async fn get_packs() -> Result<Vec<Pack>, reqwest::Error> {
    reqwest::get(PACKS_API).await?.json().await
}

pub fn card_id(pack_number: &str, pack_position: &str) -> String {
    if pack_position.parse::<u32>().is_ok() {
        format!("{:0>2}{:0>3}", pack_number, pack_position)
    // cerebro uses A/B for all double sided cards, but marvelcdb does not
    } else if pack_number == "26" && (pack_position == "2A" || pack_position == "2B") {
        format!(
            "{:0>2}{:0>3}",
            pack_number,
            atoi::<u32>(pack_position.as_bytes()).unwrap()
        )
    } else {
        format!("{:0>2}{:0>4}", pack_number, pack_position.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_parses_cards_fixture() {
        let result: Result<Vec<Card>, _> =
            serde_json::from_str(include_str!("../fixtures/marvelcdb.json"));
        assert!(result.is_ok());
    }

    #[test]
    #[ignore]
    fn it_parses_api() {
        let result = tokio_test::block_on(get_cards(None));
        assert!(result.is_ok());
    }
}
