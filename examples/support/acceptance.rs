//! Frozen card identities shared by the acceptance workloads.
use rustmage::Card;
use std::collections::BTreeSet;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn card(name: &str) -> Result<Card> {
    Card::from_name(name).ok_or_else(|| format!("unknown fixture card {name}").into())
}

pub fn color_index(color: char) -> Result<usize> {
    "WUBRG"
        .find(color)
        .ok_or_else(|| format!("unknown theme color {color}").into())
}

pub fn members(source: &str, expected: usize) -> Result<BTreeSet<Card>> {
    #[derive(serde::Deserialize)]
    struct Manifest {
        card_count: usize,
        cards: Vec<Entry>,
    }
    #[derive(serde::Deserialize)]
    struct Entry {
        name: String,
    }
    let manifest: Manifest = serde_json::from_str(source)?;
    let cards = manifest
        .cards
        .iter()
        .map(|row| card(&row.name))
        .collect::<Result<BTreeSet<_>>>()?;
    if manifest.card_count != expected || cards.len() != expected {
        return Err(format!(
            "expected {expected} distinct frozen members, found {}",
            cards.len()
        )
        .into());
    }
    if let Some(member) = cards.iter().find(|member| !member.is_supported()) {
        return Err(format!("full-set acceptance still gates {}", member.identity()).into());
    }
    Ok(cards)
}
