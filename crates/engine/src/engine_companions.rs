//! Pregame companion declarations and CR 116.2g special actions.
//! The physical card stays in the owner's outside pool until admitted.
use super::*;
use crate::cards::{CompanionCondition, PERMANENT_KINDS};
use std::collections::{HashMap, HashSet};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CompanionView {
    pub card: Card,
    pub outside: bool,
    pub action_taken: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Declaration {
    card: Card,
    slot: Option<u16>,
    action_taken: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Companions {
    declarations: [Option<Declaration>; 2],
    paying: bool,
}

impl Companions {
    /// Pool indices compact on every admission, including private searches.
    /// An identically named second copy cannot inherit this designation.
    pub(super) fn remove_slot(&mut self, owner: Player, removed: u16) -> Option<u16> {
        let slot = &mut self.declarations[owner.index()].as_mut()?.slot;
        if let Some(index) = *slot {
            *slot = if index == removed {
                None
            } else {
                Some(if index > removed { index - 1 } else { index })
            };
        }
        *slot
    }
}

fn combined_faces(card: Card) -> Option<[Card; 2]> {
    card.split_faces()
        .or_else(|| card.room().map(|room| room.halves))
}

fn unique_symbols(card: Card) -> bool {
    // Compare whole printed symbols, including repeated X or hybrid glyphs.
    // Only split cards have two mana costs at deck construction.
    let mut seen = HashSet::new();
    let mut check = |face: Card| {
        face.info().mana_cost.split('{').skip(1).all(|part| {
            part.split_once('}')
                .is_some_and(|(symbol, _)| seen.insert(symbol))
        })
    };
    if let Some(faces) = combined_faces(card) {
        faces.into_iter().all(check)
    } else {
        check(card)
    }
}

fn printed_activation(card: Card) -> bool {
    card.has_printed_activation(false)
        || card.printed_intrinsic_mana_colors().next().is_some()
        || combined_faces(card).is_some_and(|faces| {
            faces
                .into_iter()
                .any(|face| face.has_printed_activation(false))
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn companion_eligible(
        &self,
        player: Player,
        minimum: u16,
        condition: CompanionCondition,
    ) -> bool {
        use CompanionCondition::*;
        let deck = &self.state.players[player.index()].library;
        if let MinimumExtraCards(extra) = condition {
            return deck.len() >= usize::from(minimum) + usize::from(extra);
        }
        let mut names = HashSet::new();
        let mut shared = u16::MAX;
        deck.iter().all(|&id| {
            let card = self.state.objects[id as usize].card;
            let types = card.kind_mask();
            match condition {
                EvenManaValues => card.fixed_mana_value().is_multiple_of(2),
                UniqueManaSymbols => unique_symbols(card),
                CreatureSubtypes(allowed) => {
                    !card.is_creature() || allowed.iter().any(|kind| card.has_subtype(kind))
                }
                MinimumNonlandManaValue(min) => card.is_land() || card.fixed_mana_value() >= min,
                MaximumPermanentManaValue(max) => {
                    types & PERMANENT_KINDS == 0 || card.fixed_mana_value() <= max
                }
                UniqueNonlandNames => {
                    card.is_land() || {
                        let mut insert = |name: &'static str| {
                            names.insert(crate::card_names::comparison_key(name))
                        };
                        if let Some(parts) = outside_names::names(card) {
                            parts.iter().copied().all(insert)
                        } else {
                            insert(card.name())
                        }
                    }
                }
                OddNonlandManaValues => card.is_land() || card.fixed_mana_value() % 2 == 1,
                SharedNonlandType => {
                    if !card.is_land() {
                        shared &= types;
                    }
                    shared != 0
                }
                ActivatedPermanents => types & PERMANENT_KINDS == 0 || printed_activation(card),
                MinimumExtraCards(_) => unreachable!(),
            }
        })
    }

    pub(super) fn visit_companion_choices(
        &self,
        player: Player,
        minimum: u16,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        // Always prompt both players. Skipping an ineligible seat discloses facts
        // about that player's starting deck and otherwise private sideboard.
        if emit(Action::ChooseCompanion { index: None }) {
            return true;
        }
        let Some(outside) = self.state.outside_game.as_ref() else {
            return false;
        };
        let mut checks = HashMap::new();
        for (i, &card) in outside.pools[player.index()].iter().enumerate() {
            if let Some(condition) =
                crate::cards::authored::rules(card).and_then(|r| r.extras.companion)
                && *checks
                    .entry(condition)
                    .or_insert_with(|| self.companion_eligible(player, minimum, condition))
                && emit(Action::ChooseCompanion {
                    index: Some(u16::try_from(i).capacity("outside pool bound")),
                })
            {
                return true;
            }
        }
        false
    }

    pub(super) fn choose_companion(&mut self, owner: Player, slot: Option<u16>) {
        let Pending::CompanionChoice { minimum, .. } = self.state.pending else {
            unreachable!()
        };
        if let Some(index) = slot {
            self.reveal_outside_pool_card(owner, index);
            let outside = self.state.outside_game.as_mut().or_rollback("outside game");
            outside.companions.declarations[owner.index()] = Some(Declaration {
                card: outside.pools[owner.index()][usize::from(index)],
                slot,
                action_taken: false,
            });
        }
        if owner == self.state.starting {
            self.state.pending = Pending::CompanionChoice {
                player: owner.other(),
                minimum,
            };
        } else {
            self.deal_opening_hands();
        }
    }

    pub(super) fn companion_view(&self) -> Option<[Option<CompanionView>; 2]> {
        let declarations = self.state.outside_game.as_ref()?.companions.declarations;
        declarations.iter().any(Option::is_some).then(|| {
            declarations.map(|item| {
                item.map(|d| CompanionView {
                    card: d.card,
                    outside: d.slot.is_some(),
                    action_taken: d.action_taken,
                })
            })
        })
    }

    pub(super) fn can_take_companion(&self, owner: Player) -> bool {
        self.choice_hint(|| {
            self.state.outside_game.as_ref().is_some_and(|outside| {
                outside.companions.declarations[owner.index()].is_some_and(|d| {
                    !d.action_taken
                        && d.slot.is_some_and(|index| {
                            outside.pools[owner.index()].get(usize::from(index)) == Some(&d.card)
                        })
                })
            }) && self.can_fund_for(goal(owner), mana_lots::Purpose::Other)
        })
    }

    pub(super) fn companion_payment_pending(&self) -> bool {
        self.state
            .outside_game
            .as_ref()
            .is_some_and(|outside| outside.companions.paying)
    }

    pub(super) fn begin_companion(&mut self, player: Player) {
        self.state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .companions
            .paying = true;
        self.state.passes = 0;
        self.state.pending = Pending::CompanionPayment { player };
    }

    pub(super) fn pay_companion(&mut self, player: Player, payment: Mana) {
        self.spend_mana_for(player, payment, mana_lots::Purpose::Other);
        let companions = &mut self
            .state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .companions;
        companions.paying = false;
        let declaration = companions.declarations[player.index()]
            .as_mut()
            .or_rollback("pay companion");
        declaration.action_taken = true;
        let slot = declaration
            .slot
            .or_rollback("chosen companion remains outside");
        self.admit_companion(player, slot);
    }
}

pub(super) fn goal(actor: Player) -> FundingGoal {
    FundingGoal {
        actor,
        required: [0; 6],
        generic: 3,
        reserve: None,
        source: None,
    }
}
