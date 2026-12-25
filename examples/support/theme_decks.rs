//! Pool rotation and theme decks for the ECL and TMT workloads.
use super::acceptance::{Result, card, color_index};
use rustmage::Card;
use std::collections::BTreeSet;

const BASICS: [Card; 5] = [
    Card::Plains,
    Card::Island,
    Card::Swamp,
    Card::Mountain,
    Card::Forest,
];

pub fn pool_decks(members: &BTreeSet<Card>) -> Result<Vec<Vec<Card>>> {
    let mut cards = members.iter().copied().collect::<Vec<_>>();
    cards.sort_by_key(|card| (card.colors(), card.fixed_mana_value(), card.name()));
    let (lands, spells): (Vec<_>, Vec<_>) = cards.iter().copied().partition(|card| card.is_land());
    let groups = spells.chunks(9).collect::<Vec<_>>();
    if groups.is_empty() {
        return Err("pool contains no spells".into());
    }
    let count = groups.len().max(lands.len().div_ceil(6));
    let mut decks = Vec::new();
    for index in 0..count {
        let group = groups[index % groups.len()];
        let colors = group.iter().fold(0u8, |mask, card| mask | card.colors());
        let mut basics = BASICS
            .iter()
            .enumerate()
            .filter(|(i, _)| colors & (1 << i) != 0)
            .map(|(_, card)| *card)
            .collect::<Vec<_>>();
        if basics.is_empty() {
            basics.push(Card::Forest);
        }
        let mut deck = (0..24)
            .map(|i| basics[i % basics.len()])
            .collect::<Vec<_>>();
        for &card in group {
            deck.extend([card; 4]);
        }
        while deck.len() < 60 {
            deck.push(basics[deck.len() % basics.len()]);
        }
        decks.push(deck);
    }
    // Distribute every set land into real spell decks, four copies each.
    for (index, land) in lands.into_iter().enumerate() {
        let first = 4 * (index / count);
        decks[index % count][first..first + 4].fill(land);
    }
    assert_eq!(
        decks.iter().flatten().copied().collect::<BTreeSet<_>>(),
        cards.into_iter().collect()
    );
    Ok(decks)
}
pub fn theme_decks(members: &BTreeSet<Card>, source: &str) -> Result<Vec<Vec<Card>>> {
    let themes: Vec<(String, Vec<String>)> = serde_json::from_str(source)?;
    if themes.is_empty() {
        return Err("missing theme decks".into());
    }
    themes
        .into_iter()
        .map(|(colors, names)| -> Result<_> {
            if names.len() != 9 || colors.is_empty() {
                return Err(format!("theme {colors:?} requires colors and nine cards").into());
            }
            let cards = names
                .iter()
                .map(|name| card(name))
                .collect::<Result<Vec<_>>>()?;
            assert!(
                cards
                    .iter()
                    .all(|card| members.contains(card) && card.is_supported())
            );
            let lands = colors
                .chars()
                .map(|color| color_index(color).map(|i| BASICS[i]))
                .collect::<Result<Vec<_>>>()?;
            let mut deck = (0..24).map(|i| lands[i % lands.len()]).collect::<Vec<_>>();
            for card in cards {
                deck.extend([card; 4]);
            }
            Ok(deck)
        })
        .collect()
}
