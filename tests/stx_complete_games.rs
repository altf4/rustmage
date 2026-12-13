//! Complete deterministic games with Strixhaven decks and Lesson sideboards.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const LEARNED: &str = "Learn added a revealed Lesson";
const LESSON: &str = "A learned Lesson was cast";
const CAST_TRIGGER: &str = "A cast spell resolved a magecraft trigger";
const COPY_TRIGGER: &str = "An uncast copy resolved a magecraft trigger";
const BACK: &str = "A back face was cast";
const MASTERY: &str = "A reduced Mastery gave the opponent a card";
const HYBRID: &str = "A hybrid spell used both colors";
const FRACTAL: &str = "A Fractal entered and received counters";

#[derive(Default)]
struct StrixhavenMechanics {
    learned: BTreeSet<CardId>,
    receipts: Vec<Value>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|object| object.id == id)
}

fn magecraft_result(
    name: &str,
    source: ObjectRef,
    before: &Observation,
    after: &Observation,
    player: Player,
) -> bool {
    match name {
        "Witherbloom Apprentice" => {
            after.players[player.index()].life > before.players[player.index()].life
                && after.players[player.other().index()].life
                    < before.players[player.other().index()].life
        }
        "Storm-Kiln Artist" => after.objects.iter().any(|item| {
            item.zone == Zone::Battlefield
                && item.controller == player
                && item.is_token()
                && item.has_subtype("Treasure")
                && object(before, item.id).is_none()
        }),
        "Silverquill Pledgemage" | "Prismari Apprentice" | "Quandrix Pledgemage" => {
            object(before, source.card)
                .zip(object(after, source.card))
                .is_some_and(|(old, new)| {
                    old.reference == source
                        && new.reference == source
                        && (old.power, old.toughness, old.keywords)
                            != (new.power, new.toughness, new.keywords)
                })
        }
        _ => false,
    }
}

impl StrixhavenMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, result: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({"event": event, "result": result}));
    }

    fn record_new_casts(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for spell in after.stack.iter().filter(|item| {
            item.kind == StackKind::Spell
                && !item.is_copy
                && before.stack.iter().all(|previous| previous.id != item.id)
        }) {
            let Some(((source, card), cast)) = spell.source_identity().zip(spell.cast) else {
                continue;
            };
            if card.has_subtype("Lesson") && self.learned.contains(&source.card) {
                self.note(
                    coverage,
                    LESSON,
                    json!({"card":card.name(),"spell":spell.id,"payment":cast.payment}),
                );
            }
            if cast.face == CastFace::Back {
                let physical = cast
                    .physical_card
                    .expect("back face keeps its physical card");
                assert_ne!(card, physical);
                self.note(coverage, BACK, json!({"card":physical.name(),"face":card.name(),"spell":spell.id,"payment":cast.payment}));
            }
            let colors = match card.name() {
                "Silverquill Pledgemage" | "Inkling Summoning" => Some((0, 2)),
                "Prismari Pledgemage" | "Elemental Summoning" | "Teach by Example" => Some((1, 3)),
                "Quandrix Pledgemage" | "Fractal Summoning" => Some((1, 4)),
                "Lorehold Pledgemage" | "Spirit Summoning" => Some((0, 3)),
                "Pest Summoning" => Some((2, 4)),
                _ => None,
            };
            if let Some((first, second)) = colors
                && cast.payment[first] > 0
                && cast.payment[second] > 0
            {
                self.note(
                    coverage,
                    HYBRID,
                    json!({"spell":spell.id,"card":card.name(),"payment":cast.payment}),
                );
            }
        }
    }

    fn record_resolution(
        &mut self,
        coverage: &mut Coverage,
        packet: &SpellView,
        before: &Observation,
        after: &Observation,
    ) {
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        if let Some(event) = packet.related_stack
            && let Some(spell) = before.stack.iter().find(|spell| spell.id == event.id)
            && magecraft_result(card.name(), source, before, after, packet.controller)
        {
            self.note(
                coverage,
                if spell.is_copy { COPY_TRIGGER } else { CAST_TRIGGER },
                json!({"observer":card.name(),"ability":packet.id,"spell":spell.id,"caster":spell.controller}),
            );
        }
        if card.name() == "Baleful Mastery"
            && let Some(cast) = packet.cast
            && let Some(alternative) = cast.printed_mana_alternative
        {
            let opponent = cast.caster.other().index();
            if after.players[opponent].cards_drawn_this_turn
                == before.players[opponent].cards_drawn_this_turn + 1
            {
                self.note(coverage, MASTERY, json!({"spell":packet.id,"caster":cast.caster,"alternative":alternative,"payment":cast.payment}));
            }
        }
        if card.name() == "Fractal Summoning" {
            for fractal in after.objects.iter().filter(|item| {
                item.is_token()
                    && item.has_subtype("Fractal")
                    && item.zone == Zone::Battlefield
                    && item.controller == packet.controller
                    && object(before, item.id).is_none()
            }) {
                let count = fractal.counters.get(CounterKind::PlusOne);
                if count > 0 {
                    let chosen_x = packet.x.expect("Fractal Summoning chose X");
                    assert_eq!(count, u64::from(chosen_x));
                    self.note(
                        coverage,
                        FRACTAL,
                        json!({"spell":packet.id,"token":fractal.reference,"x":chosen_x,"plus_one":count}),
                    );
                }
            }
        }
    }
}

impl Mechanics for StrixhavenMechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        if view.decision == "learn" {
            return actions
                .iter()
                .position(|action| matches!(action, Action::ChooseOutsideCard { .. }));
        }
        if view.step == Step::Main1 || view.step == Step::Main2 {
            let selected = actions.iter().position(|action| {
                matches!(
                    action,
                    Action::AnnounceBack { .. } | Action::AnnouncePrintedManaAlternative { .. }
                )
            });
            if selected.is_some() {
                return selected;
            }
            if let Some(index) = actions.iter().position(|action| {
                let id = match action {
                    Action::AnnounceCast { card } | Action::Cast { card, .. } => *card,
                    _ => return false,
                };
                object(view, id).is_some_and(|exemplar| {
                    exemplar.name == "Teach by Example"
                        && view.objects.iter().any(|observer| {
                            observer.zone == Zone::Battlefield
                                && observer.controller == exemplar.controller
                                && matches!(
                                    observer.name,
                                    "Storm-Kiln Artist" | "Prismari Apprentice"
                                )
                        })
                        && view.objects.iter().any(|prospect| {
                            prospect.zone == Zone::Hand
                                && prospect.owner == exemplar.owner
                                && prospect.id != id
                                && (prospect.card.is_instant()
                                    || prospect.card.info().type_line.contains("Sorcery"))
                        })
                })
            }) {
                return Some(index);
            }
        }
        if view
            .announcing
            .as_ref()
            .and_then(SpellView::source_identity)
            .is_some_and(|(_, card)| card.name() == "Fractal Summoning")
        {
            return actions
                .iter()
                .position(|action| matches!(action, Action::ChooseX { value: 2 }));
        }
        None
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::ChooseOutsideCard { index } = action
            && before.decision == "learn"
        {
            let choice = before
                .outside_choice
                .as_ref()
                .expect("learn sideboard choice");
            let card = choice
                .pool
                .as_ref()
                .expect("the learner sees their sideboard")[usize::from(*index)];
            assert!(card.has_subtype("Lesson"));
            let learned = after
                .objects
                .iter()
                .find(|item| {
                    item.card == card
                        && item.owner == choice.owner
                        && item.zone == Zone::Hand
                        && after.known_hand.contains(&item.reference)
                        && object(before, item.id).is_none()
                })
                .expect("the selected Lesson is revealed in the learner's hand");
            self.learned.insert(learned.id);
            self.note(
                coverage,
                LEARNED,
                json!({"card": card.name(), "owner": choice.owner, "object": learned.reference}),
            );
        }
        self.record_new_casts(coverage, before, after);
        let Some(packet) = before.stack.last().filter(|item| {
            matches!(action, Action::Pass)
                && after.stack.iter().all(|remaining| remaining.id != item.id)
        }) else {
            return;
        };
        self.record_resolution(coverage, packet, before, after);
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn strixhaven_complete_games() {
    let set = members(include_str!("../data/sets/stx.json"), 280);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/stx-set-only.json")).unwrap();
    let colleges: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|pair| [&pair.p0, &pair.p1])
        .collect();
    assert_eq!((colleges.len(), workload.pairings.len()), (5, 6));
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<StrixhavenMechanics>("stx", &workload, &set, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 24);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        LEARNED,
        LESSON,
        CAST_TRIGGER,
        COPY_TRIGGER,
        BACK,
        MASTERY,
        HYBRID,
        FRACTAL,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "Strixhaven games did not exercise {event}"
        );
    }
}

#[test]
fn every_strixhaven_identity_is_playable() {
    for (name, oracle) in members(include_str!("../data/sets/stx.json"), 280) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
