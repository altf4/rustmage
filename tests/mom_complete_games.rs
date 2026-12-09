//! Natural Constructed games using only physical March of the Machine cards.
use rustmage::*;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

fn members() -> std::collections::BTreeMap<String, String> {
    complete_games::members(include_str!("../data/sets/mom.json"), 296)
}

#[derive(Default)]
struct MomMechanics;

impl Mechanics for MomMechanics {
    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let selected = match action {
            Action::ChooseConvoker { .. } => Some("convoke contribution selected"),
            Action::AttackBattle { .. } => Some("Siege attacked"),
            Action::ChooseMode { .. } => Some("mode selected"),
            _ => None,
        };
        if let Some(name) = selected {
            coverage.note(name);
        }
        let backup_resolving = matches!(action, Action::Pass)
            && before.stack.last().is_some_and(|item| {
                matches!(item.kind, StackKind::TriggeredAbility { ability: 0 })
                    && item.source_identity().is_some_and(|(_, card)| {
                        matches!(
                            card.name(),
                            "Enduring Bondwarden"
                                | "Sigiled Sentinel"
                                | "Hangar Scrounger"
                                | "Voldaren Thrillseeker"
                                | "Bola Slinger"
                                | "Saiba Cryptomancer"
                                | "Streetwise Negotiator"
                                | "Doomskar Warrior"
                        )
                    })
            });
        for object in after
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            let old = before
                .objects
                .iter()
                .find(|prior| prior.reference == object.reference);
            if old.is_none() {
                if object.has_subtype("Incubator") && object.is_token() {
                    coverage.note("Incubate token entered");
                }
                if object.battle_protector.is_some() {
                    coverage.note("Siege entered with protector");
                }
            }
            let back = object.face.as_ref().is_some_and(|face| face.back);
            if back && !old.is_some_and(|old| old.face.as_ref().is_some_and(|face| face.back)) {
                coverage.note("back face on the battlefield");
                if old.is_some_and(|prior| prior.is_token() && prior.has_subtype("Incubator")) {
                    coverage.note("Incubator transformed");
                }
            }
            if backup_resolving
                && object.counters.get(CounterKind::PlusOne)
                    > old.map_or(0, |old| old.counters.get(CounterKind::PlusOne))
            {
                coverage.note("Backup placed counters");
            }
        }
    }
}

#[test]
fn mom_complete_games_exercise_all_colors_and_set_mechanics() {
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/mom-set-only.json")).unwrap();
    assert_eq!(workload.pairings.len(), 5);
    let mut coverage = WorkloadCoverage::default();
    let members = members();
    for pair_index in 0..workload.pairings.len() {
        run_pair::<MomMechanics>("mom", &workload, &members, pair_index, &mut coverage);
    }
    assert_eq!(coverage.games, 20);
    assert_eq!(coverage.cast_colors, 31, "colors from actual spell casts");
    assert!(coverage.private_branches > 0);
    for mechanic in [
        "Backup placed counters",
        "convoke contribution selected",
        "Siege entered with protector",
        "Siege attacked",
        "Incubate token entered",
        "Incubator transformed",
        "back face on the battlefield",
    ] {
        assert!(
            coverage.events.contains_key(mechanic),
            "MOM games did not exercise {mechanic}"
        );
    }
}

#[test]
fn mom_all_296_physical_identities_are_supported() {
    for (name, identity) in members() {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(identity.as_str()));
    }
}
