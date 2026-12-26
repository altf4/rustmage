//! Constructed War of the Spark games with set-only cards and exact replay receipts.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/war.json");
const DECKS: &str = include_str!("../data/decks/war-set-only.json");
const MEMBER_COUNT: usize = 265;

const AMASS: &str = "Amass put counters on the exact controlled Zombie Army";
const PROLIFERATE: &str = "Proliferate increased a selected permanent’s existing counter";
const LOYALTY: &str = "A planeswalker paid an actual loyalty cost";
const ATTACK_WALKER: &str = "A committed attack was declared at an exact planeswalker";
const VIVIEN: &str = "Vivien privately exiled an exact looked-at card";
const FEATHER: &str = "Feather returned the exact exiled spell at an end step";
const OATH: &str = "Oath of Kaya responded to the attack on a controlled planeswalker";
const KARN: &str = "Karn publicly admitted an artifact from its controller’s sideboard";

struct FeatherReturn {
    player: Player,
    packet: u64,
    exiled: ObjectRef,
    card: Card,
}

#[derive(Default)]
struct WarMechanics {
    receipts: Vec<Value>,
    observed: BTreeSet<&'static str>,
    attacked_walkers: Vec<(u32, Player, ObjectRef)>,
    pending_returns: Vec<FeatherReturn>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|object| object.id == id)
}

fn permanent(view: &Observation, exact: ObjectRef) -> Option<&ObjectView> {
    object(view, exact.card)
        .filter(|object| object.reference == exact && object.zone == Zone::Battlefield)
}

fn named_source(view: &Observation, id: CardId, name: &str) -> bool {
    object(view, id).is_some_and(|object| object.card.name() == name)
}

fn controlled_named(view: &Observation, player: Player, name: &str) -> bool {
    view.objects.iter().any(|object| {
        object.zone == Zone::Battlefield
            && object.controller == player
            && object.card.name() == name
    })
}

fn feather_spell(card: Card) -> bool {
    matches!(card.name(), "Defiant Strike" | "Samut's Sprint")
}

fn announced_card(action: &Action) -> Option<CardId> {
    match action {
        Action::Cast { card, .. }
        | Action::AnnounceCast { card }
        | Action::BeginCast { card, .. } => Some(*card),
        _ => None,
    }
}

fn own_creature(view: &Observation, card: CardId) -> bool {
    object(view, card).is_some_and(|object| {
        object.zone == Zone::Battlefield && object.controller == view.viewer && object.is_creature()
    })
}

impl WarMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.observed.insert(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }

    fn confirm_feather_returns(&mut self, coverage: &mut Coverage, view: &Observation) {
        for expected in std::mem::take(&mut self.pending_returns) {
            if let Some(returned) = object(view, expected.exiled.card).filter(|object| {
                object.zone == Zone::Hand
                    && object.owner == expected.player
                    && object.reference != expected.exiled
                    && object.card == expected.card
            }) {
                self.note(
                    coverage,
                    FEATHER,
                    json!({
                        "packet": expected.packet,
                        "exiled": expected.exiled,
                        "returned": returned.reference,
                        "player": expected.player,
                    }),
                );
            } else if view.viewer != expected.player {
                // The next priority player may not be able to see this hand.
                self.pending_returns.push(expected);
            }
        }
    }
}

impl Mechanics for WarMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let resolving_karn = before
            .resolving
            .as_ref()
            .and_then(SpellView::source_identity)
            .is_some_and(|(_, card)| card.name() == "Karn, the Great Creator");
        if resolving_karn && let Some(search) = before.zone_search.as_ref() {
            let index = match (search.outside_open, search.selected_outside) {
                (Some(false), _) => actions.iter().position(|action| {
                    matches!(
                        action,
                        Action::OpenCombinedSearchSource {
                            source: CombinedSearchSource::Outside,
                        }
                    )
                }),
                (Some(true), None) => actions
                    .iter()
                    .position(|action| matches!(action, Action::ChooseCombinedOutsideCard { .. })),
                (Some(true), Some(_)) => actions
                    .iter()
                    .position(|action| matches!(action, Action::FinishSearch)),
                (None, _) => None,
            };
            if index.is_some() {
                return index;
            }
        }

        if !self.observed.contains(FEATHER)
            && before.delayed_steps.iter().flatten().any(|delayed| {
                delayed.steps.contains(&Step::End)
                    && delayed.item.controller == before.viewer
                    && delayed
                        .item
                        .source_identity()
                        .is_some_and(|(_, card)| card.name() == "Feather, the Redeemed")
                    && delayed.item.event_object.as_ref().is_some_and(|event| {
                        object(before, event.object.card).is_some_and(|exiled| {
                            exiled.zone == Zone::Exile
                                && exiled.reference == event.object
                                && feather_spell(exiled.card)
                        })
                    })
            })
            && let Some(index) = actions
                .iter()
                .position(|action| matches!(action, Action::FinishAttackers))
        {
            // Reach the end step for the first exact return even when the current attack could win.
            return Some(index);
        }

        if !self.observed.contains(OATH)
            && controlled_named(before, before.viewer.other(), "Oath of Kaya")
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::AttackPlaneswalker { defender, .. }
                    if permanent(before, *defender)
                        .is_some_and(|walker| walker.controller == before.viewer.other()))
            })
        {
            return Some(index);
        }

        if !self.observed.contains(FEATHER)
            && controlled_named(before, before.viewer, "Feather, the Redeemed")
        {
            let announcing = before
                .announcing
                .as_ref()
                .and_then(SpellView::source_identity)
                .is_some_and(|(_, card)| feather_spell(card));
            if let Some(index) = actions.iter().position(|action| match action {
                Action::ChooseTarget {
                    target: Target::Card(target),
                } => announcing && own_creature(before, *target),
                Action::Cast {
                    card,
                    target: Some(Target::Card(target)),
                    ..
                } => {
                    object(before, *card).is_some_and(|spell| feather_spell(spell.card))
                        && own_creature(before, *target)
                }
                Action::AnnounceCast { card } | Action::BeginCast { card, .. } => {
                    object(before, *card).is_some_and(|spell| feather_spell(spell.card))
                }
                _ => false,
            }) {
                return Some(index);
            }
        }

        if !self.observed.contains(FEATHER)
            && !controlled_named(before, before.viewer, "Feather, the Redeemed")
            && let Some(feather) = before.objects.iter().find(|object| {
                object.zone == Zone::Hand
                    && object.owner == before.viewer
                    && object.card.name() == "Feather, the Redeemed"
            })
        {
            if let Some(index) = actions
                .iter()
                .position(|action| announced_card(action) == Some(feather.id))
            {
                return Some(index);
            }

            // Keep a spell in hand for Feather when the deck can see her but cannot cast her yet.
            let (indices, alternatives): (Vec<_>, Vec<_>) = actions
                .iter()
                .enumerate()
                .filter(|(_, action)| {
                    !announced_card(action)
                        .and_then(|card| object(before, card))
                        .is_some_and(|spell| feather_spell(spell.card))
                })
                .map(|(index, action)| (index, action.clone()))
                .unzip();
            if !alternatives.is_empty() && alternatives.len() != actions.len() {
                return Some(indices[policy::smoke_index_from_observation(before, &alternatives)]);
            }
        }

        actions.iter().position(|action| match action {
            Action::Activate { card, ability, .. }
            | Action::BeginActivate { card, ability, .. }
            | Action::AnnounceActivate { card, ability, .. } => {
                *ability == 1
                    && ((!self.observed.contains(VIVIEN)
                        && named_source(before, *card, "Vivien, Champion of the Wilds"))
                        || (!self.observed.contains(KARN)
                            && named_source(before, *card, "Karn, the Great Creator")))
            }
            _ => false,
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.confirm_feather_returns(coverage, after);
        if matches!(
            action,
            Action::FinishAttackers | Action::PayAttackCost { .. } | Action::ChooseEnlist { .. }
        ) && !matches!(after.decision, "attackers" | "enlist" | "attack_payment")
        {
            for attack in &after.attack_declarations {
                let Some(CombatDefender::Planeswalker(walker)) = attack.defender else {
                    continue;
                };
                let Some(attacker) = object(before, attack.card) else {
                    continue;
                };
                assert_eq!(attacker.zone, Zone::Battlefield);
                let Some(defender) = permanent(before, walker).or_else(|| permanent(after, walker))
                else {
                    continue;
                };
                assert_eq!(defender.controller, attacker.controller.other());
                assert_ne!(defender.kinds & 64, 0);
                self.attacked_walkers
                    .push((before.turn, attacker.controller, walker));
                self.note(
                    coverage,
                    ATTACK_WALKER,
                    json!({
                        "attacker": attacker.reference, "defender": walker,
                    }),
                );
            }
        }
        if let Action::FinishProliferate = action {
            let selection = before
                .proliferate_choice
                .as_ref()
                .expect("proliferate choice");
            for &exact in &selection.selected_permanents {
                let old = permanent(before, exact).expect("selected proliferate permanent");
                if let Some(new) = permanent(after, exact) {
                    let grew = CounterKind::ALL.into_iter().any(|kind| {
                        let quantity = old.counters.get(kind);
                        quantity > 0 && new.counters.get(kind) > quantity
                    });
                    if grew {
                        self.note(coverage, PROLIFERATE, json!({ "permanent": exact }));
                    }
                }
            }
        }
        for ability in after.stack.iter().filter(|ability| {
            matches!(ability.kind, StackKind::ActivatedAbility { .. })
                && !before.stack.iter().any(|old| old.id == ability.id)
        }) {
            let Some((source, card)) = ability.source_identity() else {
                continue;
            };
            let Some(old) = permanent(before, source) else {
                continue;
            };
            let Some(new) = permanent(after, source) else {
                continue;
            };
            if old.kinds & 64 != 0 && old.counters.loyalty != new.counters.loyalty {
                assert!(new.loyalty_activated_this_turn);
                self.note(
                    coverage,
                    LOYALTY,
                    json!({
                        "packet": ability.id, "walker": source, "card": card,
                        "before": old.counters.loyalty, "after": new.counters.loyalty,
                    }),
                );
            }
        }

        let packet = before.resolving.as_ref().or_else(|| {
            let top = before.stack.last()?;
            (matches!(action, Action::Pass) && after.stack.iter().all(|item| item.id != top.id))
                .then_some(top)
        });
        let Some(packet) = packet else { return };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let player = packet.controller;
        match card.name() {
            "Dreadhorde Invasion"
            | "Lazotep Reaver"
            | "Gleaming Overseer"
            | "Aven Eternal"
            | "Callous Dismissal"
            | "Toll of the Invasion"
            | "Enter the God-Eternals"
            | "Commence the Endgame"
            | "Grim Initiate"
            | "Angrath, Captain of Chaos" => {
                for army in after.objects.iter().filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == player
                        && object.is_creature()
                        && object.has_subtype("Army")
                        && object.has_subtype("Zombie")
                }) {
                    let old =
                        permanent(before, army.reference).map_or(0, |old| old.counters.plus_one);
                    if army.counters.plus_one > old {
                        self.note(
                            coverage,
                            AMASS,
                            json!({
                                "packet": packet.id, "army": army.reference,
                                "counters": army.counters.plus_one - old,
                            }),
                        );
                    }
                }
            }
            "Vivien, Champion of the Wilds"
                if matches!(action, Action::FinishLibrarySelection) && after.viewer == player =>
            {
                let selection = before.library_selection.as_ref().expect("Vivien selection");
                assert!(!selection.public && !selection.reveal);
                for selected in &selection.selected {
                    let exiled = object(after, selected.id)
                        .filter(|object| {
                            object.zone == Zone::Exile && object.reference != selected.reference
                        })
                        .expect("Vivien's exact face-down exile is known to its caster");
                    let permission = after
                        .exile_permissions
                        .iter()
                        .find(|permission| permission.object == exiled.reference)
                        .expect("Vivien's selected card received permission");
                    assert_eq!(permission.player, player);
                    assert_eq!(permission.expiry, ExilePlayExpiry::WhileExiled);
                    assert_eq!(permission.spell_kinds.map(|kinds| kinds.get()), Some(1));
                    assert!(permission.cast_only);
                    self.note(
                        coverage,
                        VIVIEN,
                        json!({
                            "packet": packet.id, "selected": selected.reference,
                            "exiled": permission.object,
                        }),
                    );
                }
            }
            "Feather, the Redeemed"
                if matches!(packet.kind, StackKind::TriggeredAbility { .. })
                    && before.step == Step::End =>
            {
                let Some(exact) = packet.event_object.as_ref().map(|event| event.object) else {
                    return;
                };
                if let Some(exiled) = object(before, exact.card)
                    .filter(|object| object.reference == exact && object.zone == Zone::Exile)
                    && after.players[player.index()].hand_count
                        == before.players[player.index()].hand_count + 1
                {
                    assert_eq!(exiled.owner, player);
                    self.pending_returns.push(FeatherReturn {
                        player,
                        packet: packet.id,
                        exiled: exact,
                        card: exiled.card,
                    });
                    self.confirm_feather_returns(coverage, after);
                }
            }
            "Oath of Kaya"
                if packet.targets.is_empty()
                    && matches!(packet.kind, StackKind::TriggeredAbility { .. }) =>
            {
                let old = before.players[player.index()].life;
                if let Some(attacker) = packet.event_player
                    && let Some(event) = packet.event_object.as_ref()
                    && self
                        .attacked_walkers
                        .contains(&(before.turn, attacker, event.object))
                    && after.players[player.index()].life == old + 2
                    && after.players[attacker.index()].life
                        == before.players[attacker.index()].life - 2
                {
                    self.note(
                        coverage,
                        OATH,
                        json!({
                            "packet": packet.id, "oath": source,
                            "attacker": attacker, "defender": event.object,
                        }),
                    );
                }
            }
            "Karn, the Great Creator" if matches!(action, Action::FinishSearch) => {
                let Some(search) = before.zone_search.as_ref() else {
                    return;
                };
                let Some(index) = search.selected_outside else {
                    return;
                };
                let artifact = search
                    .outside_cards
                    .as_ref()
                    .expect("Karn's opened sideboard")[usize::from(index)];
                let revealed = after
                    .known_hand
                    .iter()
                    .filter(|&&exact| !before.known_hand.contains(&exact))
                    .filter_map(|exact| object(after, exact.card))
                    .find(|object| {
                        object.zone == Zone::Hand
                            && object.owner == player
                            && object.card == artifact
                    })
                    .expect("Karn's chosen sideboard artifact was publicly admitted");
                assert_ne!(revealed.kinds & 16, 0);
                self.note(
                    coverage,
                    KARN,
                    json!({
                        "packet": packet.id, "outside_slot": index, "artifact": revealed.reference,
                    }),
                );
            }
            _ => {}
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn war_of_the_spark_complete_games_exercise_five_colors_and_set_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<WarMechanics>("war", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        AMASS,
        PROLIFERATE,
        LOYALTY,
        ATTACK_WALKER,
        VIVIEN,
        FEATHER,
        OATH,
        KARN,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "WAR games did not exercise {event}"
        );
    }
}

#[test]
fn every_war_of_the_spark_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
