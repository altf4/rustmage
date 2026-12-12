//! Constructed games using only the pinned Kamigawa: Neon Dynasty membership.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const NINJUTSU: &str = "A Ninja entered tapped and attacking after ninjutsu";
const CREW: &str = "A paid Crew ability resolved and animated its Vehicle";
const RECONFIGURE: &str = "A reconfigured Equipment attached and stopped being a creature";
const SAGA: &str = "A Saga returned transformed as a new creature";
const MODIFIED: &str = "A modified attacker dealt combat damage to a player";
const SHRINE: &str = "A Shrine's end-step ability created a Spirit";
const CHANNEL: &str = "Greater Tanuki's channel ability put a basic land onto the battlefield";
const ANVIL: &str = "Oni-Cult Anvil created a colorless Construct on its controller’s turn";
const SAMURAI: &str =
    "Eiganjo Exemplar increased the power of the sole attacking Samurai or Warrior";

#[derive(Default)]
struct NeoMechanics {
    paid_shrine: bool,
    used_ninjutsu: bool,
    receipts: Vec<Value>,
}

fn permanent(view: &Observation, r: ObjectRef) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|o| o.reference == r && o.zone == Zone::Battlefield)
}
fn land_count(view: &Observation, p: Player) -> usize {
    view.objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == p && o.kinds & 2 != 0)
        .count()
}

impl NeoMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.paid_shrine |= event == SHRINE;
        self.used_ninjutsu |= event == NINJUTSU;
        self.receipts
            .push(json!({"event": event, "details": details}));
    }
}

// A packet at the top of the stack can still be answered. Read its effect only
// while it is resolving, or on the pass that actually removed it from the stack.
fn resolving_packet<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    before.resolving.as_ref().or_else(|| {
        let packet = before.stack.last()?;
        (matches!(action, Action::Pass) && !after.stack.iter().any(|item| item.id == packet.id))
            .then_some(packet)
    })
}

impl Mechanics for NeoMechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let has_exemplar = view.objects.iter().any(|o| {
            o.zone == Zone::Battlefield
                && o.controller == view.viewer
                && o.name == "Eiganjo Exemplar"
        });
        if view.step == Step::Attackers && has_exemplar {
            // While declaring attackers, this is the actor's private selection.
            // Individual objects do not become attacking until the declaration commits.
            if view.attackers.is_empty() {
                if let Some(index) = actions.iter().position(|action| {
                    matches!(action,
                        Action::Attack { card } if view.objects.iter().any(|o| o.id == *card
                            && (o.has_subtype("Samurai") || o.has_subtype("Warrior")))
                    )
                }) {
                    return Some(index);
                }
            } else if view.attackers.len() == 1
                && let Some(index) = actions
                    .iter()
                    .position(|action| matches!(action, Action::FinishAttackers))
            {
                return Some(index);
            }
        }
        if let Some((source, card)) = view
            .announcing
            .as_ref()
            .and_then(SpellView::source_identity)
            && card.name() == "Oni-Cult Anvil"
            && let Some((index, _)) = actions
                .iter()
                .enumerate()
                .filter_map(|(index, action)| {
                    let Action::ChooseAdditionalCost { object } = action else {
                        return None;
                    };
                    (*object != source).then(|| {
                        (
                            index,
                            permanent(view, *object).is_some_and(ObjectView::is_token),
                        )
                    })
                })
                .max_by_key(|(_, token)| *token)
        {
            return Some(index);
        }
        if view.decision != "priority" || !view.stack.is_empty() {
            return None;
        }
        if view.active == view.viewer
            && view.step == Step::Main1
            && let Some(index) = actions
                .iter()
                .position(|action| matches!(action, Action::PlayLand { .. }))
        {
            return Some(index);
        }
        if !self.paid_shrine
            && view.active == view.viewer
            && matches!(view.step, Step::Main1 | Step::Main2)
            && view.objects.iter().any(|o| {
                o.zone == Zone::Battlefield
                    && o.controller == view.viewer
                    && o.name == "Go-Shintai of Shared Purpose"
            })
            && view.objects.iter().any(|o| {
                o.zone == Zone::Battlefield
                    && o.controller == view.viewer
                    && o.kinds & 2 != 0
                    && !o.tapped
            })
        {
            // Give the white Shrine a chance to pay its end-step trigger.
            return actions
                .iter()
                .position(|action| matches!(action, Action::Pass));
        }
        if let Some(index) = actions.iter().position(|action| {
            let Action::AnnounceActivate { card, .. } = *action else {
                return false;
            };
            let Some(o) = view.objects.iter().find(|o| o.id == card) else {
                return false;
            };
            let keywords = o.card.info().oracle_keywords;
            if o.zone == Zone::Hand {
                return keywords.contains(&"Ninjutsu")
                    || (o.name == "Greater Tanuki" && land_count(view, view.viewer) < 6);
            }
            o.zone == Zone::Battlefield
                && view.active == view.viewer
                && view.step == Step::Main1
                && (o.attached_to.is_none() && keywords.contains(&"Reconfigure")
                    || o.has_subtype("Vehicle") && !o.is_creature() && !o.entered_this_turn)
        }) {
            return Some(index);
        }
        // Reserving mana before blockers lets ninjutsu see its actual timing window.
        if !self.used_ninjutsu
            && view.step == Step::Main1
            && view.active == view.viewer
            && view.objects.iter().any(|o| {
                o.zone == Zone::Hand
                    && o.owner == view.viewer
                    && o.card.info().oracle_keywords.contains(&"Ninjutsu")
            })
            && view.objects.iter().any(|o| {
                o.zone == Zone::Battlefield
                    && o.controller == view.viewer
                    && o.is_creature()
                    && !o.tapped
                    && !o.summoning_sick
            })
        {
            return actions
                .iter()
                .position(|action| matches!(action, Action::Pass));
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
        for hit in &after.combat_damaged_players {
            if !before.combat_damaged_players.contains(hit)
                && permanent(before, hit.source).is_some_and(|o| {
                    o.modified && o.attacking && o.controller.other() == hit.player
                })
            {
                self.note(coverage, MODIFIED, json!(hit));
            }
        }
        let Some(packet) = resolving_packet(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let controller = packet.controller;
        match packet.kind {
            StackKind::ActivatedAbility { .. } => {
                if let Some(defender) = packet.ninjutsu_defender
                    && before
                        .objects
                        .iter()
                        .any(|o| o.reference == source && o.zone == Zone::Hand)
                    && let Some(entrant) = after.objects.iter().find(|o| {
                        o.id == source.card
                            && o.reference != source
                            && o.zone == Zone::Battlefield
                            && o.controller == controller
                            && o.tapped
                            && o.attacking
                            && o.has_subtype("Ninja")
                    })
                    && after.attack_declarations.iter().any(|attack| {
                        attack.card == entrant.id && attack.defender == Some(defender)
                    })
                {
                    self.note(
                        coverage,
                        NINJUTSU,
                        json!([packet.id, source, entrant.reference, defender]),
                    );
                }
                if let Some(crew) = &packet.crew
                    && !packet.is_copy
                    && !crew.contributors.is_empty()
                    && permanent(before, source)
                        .is_some_and(|o| !o.is_creature() && o.has_subtype("Vehicle"))
                    && permanent(after, source).is_some_and(ObjectView::is_creature)
                    && after.crewed_vehicles.iter().any(|row| {
                        row.vehicle == source
                            && row.resolved
                            && crew
                                .contributors
                                .iter()
                                .all(|object| row.contributors.contains(object))
                    })
                {
                    self.note(
                        coverage,
                        CREW,
                        json!([packet.id, source, crew.contributors]),
                    );
                }
                if card.info().oracle_keywords.contains(&"Reconfigure")
                    && permanent(before, source)
                        .is_some_and(|o| o.is_creature() && o.attached_to.is_none())
                    && let Some(equipment) = permanent(after, source)
                    && !equipment.is_creature()
                    && let Some(recipient) = equipment.attached_to
                    && packet
                        .targets
                        .iter()
                        .any(|target| target.object == Some(recipient))
                    && permanent(after, recipient).is_some_and(|o| o.modified && o.is_creature())
                {
                    self.note(coverage, RECONFIGURE, json!([packet.id, source, recipient]));
                }
                if card.name() == "Greater Tanuki"
                    && matches!(action, Action::FinishSearch)
                    && before
                        .objects
                        .iter()
                        .any(|o| o.id == source.card && o.zone == Zone::Graveyard)
                    && let Some(search) = &before.search_choice
                    && let [id] = search.selected.as_slice()
                    && let Some(selected) = search
                        .cards
                        .iter()
                        .find(|o| o.id == *id && o.zone == Zone::Library && o.card.is_basic_land())
                    && let Some(land) = after.objects.iter().find(|o| {
                        o.id == *id
                            && o.card == selected.card
                            && o.zone == Zone::Battlefield
                            && o.reference != selected.reference
                            && o.controller == controller
                            && o.tapped
                    })
                {
                    self.note(
                        coverage,
                        CHANNEL,
                        json!([packet.id, card.name(), land.reference, land.name]),
                    );
                }
            }
            StackKind::TriggeredAbility { .. } => {
                if permanent(before, source).is_some_and(|o| o.has_subtype("Saga"))
                    && let Some(entrant) = after.objects.iter().find(|o| {
                        o.id == source.card
                            && o.reference != source
                            && o.zone == Zone::Battlefield
                            && o.is_creature()
                            && o.face
                                .as_ref()
                                .is_some_and(|face| face.back && face.physical_card == card)
                    })
                {
                    self.note(
                        coverage,
                        SAGA,
                        json!([packet.id, source, entrant.reference, entrant.name]),
                    );
                }
                if card.name() == "Eiganjo Exemplar"
                    && let [id] = before.attackers.as_slice()
                    && let Some(attacker) = before.objects.iter().find(|o| {
                        o.id == *id
                            && o.attacking
                            && o.controller == controller
                            && (o.has_subtype("Samurai") || o.has_subtype("Warrior"))
                    })
                    && permanent(after, attacker.reference).is_some_and(|o| {
                        o.power == attacker.power + 1 && o.toughness == attacker.toughness + 1
                    })
                {
                    self.note(
                        coverage,
                        SAMURAI,
                        json!([packet.id, source, attacker.reference]),
                    );
                }
                let (event, factory) = match card.name() {
                    "Go-Shintai of Shared Purpose" if before.step == Step::End => {
                        (SHRINE, "@token/neo-colorless-spirit")
                    }
                    "Oni-Cult Anvil" => (ANVIL, "@token/neo-construct"),
                    _ => return,
                };
                if before.active != controller {
                    return;
                }
                let entrants: Vec<_> = after
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == Zone::Battlefield
                            && o.controller == controller
                            && o.colors == 0
                            && o.token
                                .as_ref()
                                .is_some_and(|token| token.factory_identity == factory)
                            && permanent(before, o.reference).is_none()
                    })
                    .map(|o| o.reference)
                    .collect();
                let expected = if event == SHRINE {
                    before
                        .objects
                        .iter()
                        .filter(|o| {
                            o.zone == Zone::Battlefield
                                && o.controller == controller
                                && o.has_subtype("Shrine")
                        })
                        .count()
                } else {
                    1
                };
                if !entrants.is_empty() && entrants.len() == expected {
                    self.note(coverage, event, json!([packet.id, source, entrants]));
                }
            }
            _ => {}
        }
    }
    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn neon_dynasty_games_exercise_all_colors_and_the_set_mechanics() {
    let set = members(include_str!("../data/sets/neo.json"), 287);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/neo-set-only.json")).unwrap();
    let deck_ids: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|pair| [&pair.p0, &pair.p1])
        .collect();
    assert_eq!(deck_ids.len(), 7);
    assert_eq!(workload.pairings.len(), 7);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<NeoMechanics>("neo", &workload, &set, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 28);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        NINJUTSU,
        CREW,
        RECONFIGURE,
        SAGA,
        MODIFIED,
        SHRINE,
        CHANNEL,
        SAMURAI,
        ANVIL,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "NEO games did not exercise {event}"
        );
    }
}

#[test]
fn every_neon_dynasty_identity_is_playable() {
    for (name, oracle_id) in members(include_str!("../data/sets/neo.json"), 287) {
        let card = Card::from_name(&name).unwrap();
        assert_eq!(card.info().oracle_id, Some(oracle_id.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
