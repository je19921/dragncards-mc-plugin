use crate::{
    cerebro::{CardType, Classification},
    dragncards::{
        database::{self, CardBack},
        decks::{Card as DeckCard, DeckList, PreBuiltDeck},
    },
    marvelcdb::{self, TypeCode},
};

pub const PACK_CODE: &str = "fne";
const RAW_IMAGE_BASE: &str =
    "https://raw.githubusercontent.com/je19921/dragncards-mc-plugin/feature/fear-no-evil/images/fne";

const DAREDEVIL_PRECON_CODES: &[&str] = &[
    "60001a", "60002", "60003", "60004", "60005", "60006", "60007", "60008", "60009", "60010",
    "60011", "60012", "60013", "60014", "60015", "60016", "60017", "60018", "60019", "60020",
    "60021", "60022", "60023", "60024", "60025", "60026", "60027", "60028", "60029", "60030",
    "60031", "60032", "60033", "60034", "60035", "60036",
];
const DAREDEVIL_BUNDLE_CODES: &[&str] = &[
    "60002", "60003", "60004", "60005", "60006", "60032", "60033", "60034", "60035", "60036",
];
const DAREDEVIL_NEMESIS_CODES: &[&str] = &["60033", "60034", "60035", "60036"];
const ECHO_PRECON_CODES: &[&str] = &[
    "60037a", "60038", "60039", "60040a", "60040b", "60040c", "60041", "60042", "60043", "60044",
    "60045", "60046", "60047", "60048", "60049", "60050", "60051", "60052", "60053", "60054",
    "60055", "60056", "60057", "60058", "60059", "60060", "60061", "60062", "60063", "60064",
];
const ECHO_BUNDLE_CODES: &[&str] = &["60060", "60061", "60062", "60063", "60064"];
const ECHO_NEMESIS_CODES: &[&str] = &["60061", "60062", "60063", "60064"];

pub fn database_cards(marvelcdb_cards: &[marvelcdb::Card]) -> Vec<database::Card> {
    fear_no_evil_cards(marvelcdb_cards)
        .into_iter()
        .map(database_card)
        .collect()
}

pub fn pre_built_decks(marvelcdb_cards: &[marvelcdb::Card]) -> Vec<(String, PreBuiltDeck)> {
    vec![
        hero_precon("Daredevil", DAREDEVIL_PRECON_CODES, marvelcdb_cards),
        hero_bundle("Daredevil", DAREDEVIL_BUNDLE_CODES, marvelcdb_cards),
        nemesis_set("Daredevil", DAREDEVIL_NEMESIS_CODES, marvelcdb_cards),
        hero_precon("Echo", ECHO_PRECON_CODES, marvelcdb_cards),
        hero_bundle("Echo", ECHO_BUNDLE_CODES, marvelcdb_cards),
        nemesis_set("Echo", ECHO_NEMESIS_CODES, marvelcdb_cards),
    ]
}

pub fn hero_deck_lists() -> Vec<DeckList> {
    vec![
        DeckList {
            label: String::from("Daredevil"),
            deck_list_id: String::from("Daredevil (Hero)"),
        },
        DeckList {
            label: String::from("Echo"),
            deck_list_id: String::from("Echo (Hero)"),
        },
    ]
}

pub fn nemesis_deck_lists() -> Vec<DeckList> {
    vec![
        DeckList {
            label: String::from("Daredevil Nemesis"),
            deck_list_id: String::from("Daredevil Nemesis (Nemesis)"),
        },
        DeckList {
            label: String::from("Echo Nemesis"),
            deck_list_id: String::from("Echo Nemesis (Nemesis)"),
        },
    ]
}

pub fn contains_fear_no_evil(cards: &[database::Card]) -> bool {
    cards.iter().any(|card| card.marvelcdb_id == "60038")
}

fn fear_no_evil_cards(marvelcdb_cards: &[marvelcdb::Card]) -> Vec<&marvelcdb::Card> {
    let mut cards = marvelcdb_cards
        .iter()
        .filter(|card| card.pack_code == PACK_CODE)
        .collect::<Vec<_>>();
    cards.sort_by(|a, b| a.code.cmp(&b.code));
    cards
}

fn database_card(card: &marvelcdb::Card) -> database::Card {
    database::Card {
        database_id: database::uuid(&card.code),
        cerebro_id: card.code.clone(),
        marvelcdb_id: card.code.clone(),
        name: card.real_name.clone().unwrap_or_else(|| card.name.clone()),
        subname: card.subname.clone(),
        r#type: card_type(&card.type_code),
        classification: classification(&card.faction_code),
        image_url: image_url(card),
        card_back: card_back(&card.type_code),
        traits: card.real_traits.clone().or_else(|| card.traits.clone()),
        hand_size: card.hand_size,
        hit_points_fixed: card.health,
        hit_points_scaling: None,
        set: card.card_set_name.clone(),
        stage: None,
        starting_threat_fixed: card.base_threat.or(card.threat),
        starting_threat_scaling: None,
        acceleration_fixed: card.scheme_acceleration,
        acceleration_scaling: None,
        acceleration: None,
        amplify: card.scheme_amplify,
        crisis: card.scheme_crisis,
        hazard: card.scheme_hazard,
        toughness: card_text(card).contains("Toughness."),
        permanent: card.permanent.unwrap_or(false) || card_text(card).contains("Permanent."),
        nemesis_minion: card.type_code == TypeCode::Minion
            && card.card_set_type_name_code.as_deref() == Some("nemesis")
            && card.set_position == Some(1),
        victory: victory(card),
    }
}

fn hero_precon(
    hero_name: &str,
    codes: &[&str],
    marvelcdb_cards: &[marvelcdb::Card],
) -> (String, PreBuiltDeck) {
    let label = format!("{hero_name} (Hero)");
    (
        label.clone(),
        PreBuiltDeck {
            label,
            cards: deck_cards(codes, marvelcdb_cards),
            post_load_action_list: None,
        },
    )
}

fn hero_bundle(
    hero_name: &str,
    codes: &[&str],
    marvelcdb_cards: &[marvelcdb::Card],
) -> (String, PreBuiltDeck) {
    let label = format!("{hero_name} (Hero) [marvelcdb bundle]");
    (
        label.clone(),
        PreBuiltDeck {
            label,
            cards: deck_cards(codes, marvelcdb_cards),
            post_load_action_list: None,
        },
    )
}

fn nemesis_set(
    hero_name: &str,
    codes: &[&str],
    marvelcdb_cards: &[marvelcdb::Card],
) -> (String, PreBuiltDeck) {
    let label = format!("{hero_name} Nemesis (Nemesis)");
    (
        label.clone(),
        PreBuiltDeck {
            label,
            cards: deck_cards(codes, marvelcdb_cards),
            post_load_action_list: None,
        },
    )
}

fn deck_cards(codes: &[&str], marvelcdb_cards: &[marvelcdb::Card]) -> Vec<DeckCard> {
    codes
        .iter()
        .filter_map(|code| {
            marvelcdb_cards
                .iter()
                .find(|card| card.code == *code)
                .map(deck_card)
        })
        .collect()
}

fn deck_card(card: &marvelcdb::Card) -> DeckCard {
    DeckCard {
        load_group_id: load_group_id(card).to_string(),
        quantity: card
            .deck_limit
            .map_or(card.quantity, |limit| std::cmp::min(card.quantity, limit)),
        database_id: database::uuid(&card.code),
        _name: card.real_name.clone().unwrap_or_else(|| card.name.clone()),
    }
}

fn load_group_id(card: &marvelcdb::Card) -> &'static str {
    match card.type_code {
        TypeCode::Hero | TypeCode::AlterEgo => "playerNPlay1",
        TypeCode::Obligation => "sharedEncounterDeck",
        TypeCode::Minion | TypeCode::SideScheme | TypeCode::Treachery | TypeCode::Attachment => {
            "playerNNemesisSet"
        }
        _ if card.card_set_name.as_deref() == Some("Sense Deck") => "playerNDeck2",
        _ => "playerNDeck",
    }
}

fn card_type(card_type: &TypeCode) -> CardType {
    match card_type {
        TypeCode::Hero => CardType::Hero,
        TypeCode::Ally => CardType::Ally,
        TypeCode::AlterEgo => CardType::AlterEgo,
        TypeCode::Attachment => CardType::Attachment,
        TypeCode::Environment => CardType::Environment,
        TypeCode::Event => CardType::Event,
        TypeCode::EvidenceMeans => CardType::EvidenceMeans,
        TypeCode::EvidenceMotive => CardType::EvidenceMotive,
        TypeCode::EvidenceOpportunity => CardType::EvidenceOpportunity,
        TypeCode::Leader => CardType::Leader,
        TypeCode::MainScheme => CardType::MainScheme,
        TypeCode::Minion => CardType::Minion,
        TypeCode::Obligation => CardType::Obligation,
        TypeCode::PlayerSideScheme => CardType::PlayerSideScheme,
        TypeCode::Resource => CardType::Resource,
        TypeCode::SideScheme => CardType::SideScheme,
        TypeCode::Support => CardType::Support,
        TypeCode::Treachery => CardType::Treachery,
        TypeCode::Upgrade => CardType::Upgrade,
        TypeCode::Villain => CardType::Villain,
    }
}

fn classification(faction_code: &str) -> Classification {
    match faction_code {
        "aggression" => Classification::Aggression,
        "basic" => Classification::Basic,
        "determination" => Classification::Determination,
        "hero" => Classification::Hero,
        "justice" => Classification::Justice,
        "leadership" => Classification::Leadership,
        "pool" => Classification::Pool,
        "protection" => Classification::Protection,
        _ => Classification::Encounter,
    }
}

fn card_back(card_type: &TypeCode) -> CardBack {
    match card_type {
        TypeCode::Hero | TypeCode::AlterEgo | TypeCode::MainScheme => CardBack::MultiSided,
        TypeCode::Villain => CardBack::Villain,
        TypeCode::Ally
        | TypeCode::Event
        | TypeCode::PlayerSideScheme
        | TypeCode::Resource
        | TypeCode::Support
        | TypeCode::Upgrade => CardBack::Player,
        _ => CardBack::Encounter,
    }
}

fn image_url(card: &marvelcdb::Card) -> String {
    let name = card.real_name.as_ref().unwrap_or(&card.name);
    format!("{RAW_IMAGE_BASE}/{}-{}.jpg", card.code, image_slug(name))
}

fn image_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;

    for character in name.to_ascii_lowercase().replace('&', "and").chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(character);
            separator = false;
        } else {
            separator = true;
        }
    }

    slug
}

#[allow(dead_code)]
fn hall_of_heroes_image_url(code: &str) -> Option<&'static str> {
    match code {
        "60001a" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_daredevil.png"),
        "60001b" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_matt-murdoch.png"),
        "60002" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_acute-tactility.png"),
        "60003" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_enhanced-olfaction.png"),
        "60004" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_heightened-hearing.png"),
        "60005" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_radar-sense.png"),
        "60006" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_superior-taste.png"),
        "60007" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_elektra-1.png"),
        "60008" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_cross-examination.png"),
        "60009" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_deposition.png"),
        "60010" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_living-lie-detector.png"),
        "60011" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/dd2.jpg"),
        "60012" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_focus-the-senses.png"),
        "60013" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_foggy-nelson.png"),
        "60014" => Some("https://drive.google.com/uc?export=download&id=1G8r_zCGK4nqvuCCBwwSvLf6QRs2KDsE5"),
        "60015" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_nelson-and-murdoch.png"),
        "60016" => Some("https://drive.google.com/uc?export=download&id=19gMd32X4ZjGXB_k5my6Nffn8STMo0lFh"),
        "60017" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/dd1.jpg"),
        "60018" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_the-man-without-fear.png"),
        "60019" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_blindspot.png"),
        "60020" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_46.webp"),
        "60021" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_48.webp"),
        "60022" => Some("https://drive.google.com/uc?export=download&id=1RgD9RryBI6cdYMy0NIdzLp4l4PJSCnTs"),
        "60023" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_know-your-enemy.png"),
        "60024" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_de-escalation.png"),
        "60025" => Some("https://drive.google.com/uc?export=download&id=14yflovhdpwCllD7bMQj2DuyhvMTU80gf"),
        "60026" => Some("https://drive.google.com/uc?export=download&id=1a3ns9AAKlxTIb61IdUlByl1JccKQL96Z"),
        "60027" => Some("https://drive.google.com/uc?export=download&id=1loNHsJSopcAT-bgBR5UsfVPril1Xqped"),
        "60028" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_stealth-training.png"),
        "60029" => Some("https://drive.google.com/uc?export=download&id=1RQrBeeQDlAECAnU4GWtgHb3hIeZfz11_"),
        "60030" => Some("https://drive.google.com/uc?export=download&id=1eka-wdBssPucwOURqvc8ellzk1DK0f7f"),
        "60031" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_card_dance-with-the-devil.png"),
        "60032" => Some("https://drive.google.com/uc?export=download&id=1WQD8GooaKrBdX-2AM9UTs_ctObU1queS"),
        "60033" => Some("https://drive.google.com/uc?export=download&id=1J1z-ippPc1LOWOBNVJWr4PTrZYePM44Q"),
        "60034" => Some("https://drive.google.com/uc?export=download&id=1qHe5AAJ0qFMR3AnPm-_ubHS8dJJgdX3l"),
        "60035" => Some("https://drive.google.com/uc?export=download&id=1dc-3Egh6Z97ZI5BBcnZY6-dOXj6hTtDD"),
        "60036" => Some("https://drive.google.com/uc?export=download&id=11qmhv-qtpoSTs54yrUwiwCXjDeN1qPYY"),
        "60037a" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_echo.png"),
        "60037b" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_maya-lopez.png"),
        "60038" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/image-2.webp"),
        "60039" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_daredevil.png"),
        "60040a" | "60040b" | "60040c" => {
            Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_photographic-reflexes.png")
        }
        "60041" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_study-the-tape.png"),
        "60042" => Some("https://drive.google.com/uc?export=download&id=1MpPvaSxq7Ivn0edP1lsoBsbTiPfcVe77"),
        "60043" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_american-sign-language.png"),
        "60044" => Some("https://drive.google.com/uc?export=download&id=1np-l4gNp3jhqY94wQB3fJ6eAQQ5Fjt-N"),
        "60045" => Some(
            "https://raw.githubusercontent.com/je19921/dragncards-mc-plugin/feature/fear-no-evil/images/fne/60045-echos-katana.jpg",
        ),
        "60046" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_improvisation.png"),
        "60047" => Some(
            "https://raw.githubusercontent.com/je19921/dragncards-mc-plugin/feature/fear-no-evil/images/fne/60047-muscle-memory.jpg",
        ),
        "60048" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_army-of-one.png"),
        "60049" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_get-their-attention.png"),
        "60050" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_in-harms-way.png"),
        "60051" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_echo_cards54.webp"),
        "60052" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/05/mc60_echo_cards64.webp"),
        "60053" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_ronin.png"),
        "60054" => Some("https://drive.google.com/uc?export=download&id=1HUS-5zobd470koaYJaHw0RFbS1kbkKlE"),
        "60055" => Some("https://hallofheroeslcg.com/wp-content/uploads/2026/04/mc60_card_see-no-evil-hear-no-evil.png"),
        "60056" => Some("https://drive.google.com/uc?export=download&id=1Rm-8dQH1qr7p2hslZ1F4Sya-1EdIELD1"),
        "60057" => Some("https://drive.google.com/uc?export=download&id=1lh0tGr1St5sEmghGt76fa--hKYImBVx3"),
        "60058" => Some("https://drive.google.com/uc?export=download&id=1tSAZFe2Qt_KpBPEx6_DbXWK0H8zbz6Xr"),
        "60059" => Some("https://drive.google.com/uc?export=download&id=1xTLwQoGQHN9LxDl5bj3UOSS03ImxJ0U_"),
        "60060" => Some("https://drive.google.com/uc?export=download&id=1qhe_S-PfEbTwwE7VsisJ9YwX-C0KpCAN"),
        "60061" => Some("https://drive.google.com/uc?export=download&id=1kB6X29MqPN-IVJvuB5SPGQ_ci6IdiLJW"),
        "60062" => Some("https://drive.google.com/uc?export=download&id=1Z4LF3PYgCir5CbXlCI-2Ke9mVdGn6Rsh"),
        "60063" => Some("https://drive.google.com/uc?export=download&id=1YUIgZcUIILQLGK-XML8DE7F5xNgSHh38"),
        "60064" => Some("https://drive.google.com/uc?export=download&id=1Gc5R0O6AnhUM1rZWnohQrDDS6Nm5wavz"),
        _ => None,
    }
}

fn card_text(card: &marvelcdb::Card) -> String {
    card.real_text
        .clone()
        .or_else(|| card.text.clone())
        .unwrap_or_default()
}

fn victory(card: &marvelcdb::Card) -> Option<i64> {
    let text = card_text(card);
    text.split("Victory ")
        .nth(1)
        .and_then(|remaining| remaining.split('.').next())
        .and_then(|value| value.parse::<i64>().ok())
}
