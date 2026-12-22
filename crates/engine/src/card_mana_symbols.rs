//! Immutable printed symbols, independently of payment alternatives or reductions.
use super::{Card, ChoiceColor, ManaCost, PhyrexianSymbol};

/// Replace the printed primary assignment of each flexible symbol in turn,
/// keeping distinct mana and life totals and dropping duplicate assignments.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn phyrexian_payment_options(
    base: ManaCost,
    symbols: impl IntoIterator<Item = PhyrexianSymbol>,
) -> Vec<(ManaCost, u16)> {
    let mut options = vec![(base, 0u16)];
    for symbol in symbols {
        let (primary, secondary) = symbol.colors();
        let mut expanded = Vec::new();
        for &(cost, life) in &options {
            let mut discounted = cost;
            discounted.colored[primary.index()] = discounted.colored[primary.index()]
                .checked_sub(1)
                .expect("Phyrexian symbol requires its primary color in the mana base");
            let alternate_color = secondary.map(|color| {
                let mut alternative = discounted;
                alternative.colored[color.index()] = alternative.colored[color.index()]
                    .checked_add(1)
                    .expect("Phyrexian mana quantity");
                (alternative, life)
            });
            for option in [
                (cost, life),
                (
                    discounted,
                    life.checked_add(2).expect("Phyrexian life cost"),
                ),
            ]
            .into_iter()
            .chain(alternate_color)
            {
                if !expanded.contains(&option) {
                    expanded.push(option);
                }
            }
        }
        options = expanded;
    }
    options
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn count(cost: &str, color: ChoiceColor) -> u64 {
    count_colors(cost, 1 << color.index())
}

fn count_colors(cost: &str, colors: u8) -> u64 {
    cost.split('{')
        .skip(1)
        .filter(|part| {
            part.split_once('}').is_some_and(|(symbol, _)| {
                symbol.split('/').any(|component| {
                    let bit = match component {
                        "W" => 1,
                        "U" => 2,
                        "B" => 4,
                        "R" => 8,
                        "G" => 16,
                        _ => 0,
                    };
                    colors & bit != 0
                })
            })
        })
        .count() as u64
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Card {
    /// Chosen immutable face mana cost, not the actual mana spent to cast it.
    #[doc(hidden)]
    pub fn mana_symbols_of_color(self, color: ChoiceColor) -> u64 {
        count(self.info().mana_cost, color)
    }

    /// A hybrid glyph contributes once even if both halves match (CR 700.5).
    #[doc(hidden)]
    pub fn mana_symbols_of_colors(self, colors: u8) -> u64 {
        count_colors(self.info().mana_cost, colors)
    }

    /// Each hybrid or Phyrexian glyph counts once, regardless of how it can be paid.
    #[doc(hidden)]
    pub fn colored_mana_symbol_count(self) -> usize {
        colored_count(self.info().mana_cost)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn colored_count(cost: &str) -> usize {
    cost.split('{')
        .skip(1)
        .filter(|part| {
            part.split_once('}').is_some_and(|(symbol, _)| {
                symbol.split('/').any(
                    |component| matches!(component.as_bytes(), [color] if b"WUBRG".contains(color)),
                )
            })
        })
        .count()
}

/// Payment alternatives of printed mana symbols, without alternate spell costs.
/// This is mana notation metadata; no Oracle rules text is interpreted.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedManaCost {
    pub options: Vec<super::ManaCost>,
    pub x_symbols: u32,
}
/// Base mana declarations for a grant that copies a card's mana cost.
/// A Phyrexian symbol starts with its primary color. Callers expand the
/// authored symbols into mana and life choices before checking funding.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn granted_cost(card: Card, mana: &str) -> Option<PrintedManaCost> {
    if card.has_phyrexian_spell_cost() {
        let (colored, generic) = card.cost();
        return Some(PrintedManaCost {
            options: vec![ManaCost { colored, generic }],
            x_symbols: u32::from(card.x_symbols()),
        });
    }
    printed_cost(mana)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn printed_cost(cost: &str) -> Option<PrintedManaCost> {
    use super::ManaCost;
    if cost.is_empty() {
        return None;
    }
    let mut result = PrintedManaCost {
        options: vec![ManaCost {
            colored: [0; 6],
            generic: 0,
        }],
        x_symbols: 0,
    };
    let mut input = cost;
    while !input.is_empty() {
        let (symbol, remaining) = input.strip_prefix('{')?.split_once('}')?;
        input = remaining;
        if symbol == "X" {
            result.x_symbols = result.x_symbols.checked_add(1)?;
            continue;
        }
        let mut alternatives = Vec::new();
        for part in symbol.split('/') {
            let mut mana = ManaCost {
                colored: [0; 6],
                generic: 0,
            };
            if let Some(color) = b"WUBRGC".iter().position(|&c| part.as_bytes() == [c]) {
                mana.colored[color] = 1
            } else {
                mana.generic = part.parse().ok()?
            }
            alternatives.push(mana);
        }
        let mut expanded = Vec::new();
        for base in result.options {
            for addition in &alternatives {
                let mut next = base;
                next.generic = next.generic.checked_add(addition.generic)?;
                for color in 0..6 {
                    next.colored[color] =
                        next.colored[color].checked_add(addition.colored[color])?
                }
                if !expanded.contains(&next) {
                    expanded.push(next)
                }
            }
        }
        result.options = expanded;
    }
    Some(result)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub enum ManaOptions {
    Static(super::ManaCostOptions),
    Printed(std::vec::IntoIter<super::ManaCost>),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Iterator for ManaOptions {
    type Item = super::ManaCost;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Static(costs) => costs.next(),
            Self::Printed(costs) => costs.next(),
        }
    }
}
