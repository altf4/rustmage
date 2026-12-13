use crate::interoperability::{finish_resolution, take};
use crate::observed::*;
use crate::support::{cast, put, reject, scenario, stats};
use rustmage_core::{cards::*, engine::*};

fn exile_one_in_response(game: &mut Game, ooze: CardId, grave: CardId) {
    let controller = game.object_view(ooze).controller;
    if game.actor() != Some(controller) {
        take(game, Action::Pass);
    }
    game.state.players[controller.index()].mana[4] += 1;
    take(game, activate(ooze));
    take(game, target(grave));
    pay(game);
    pass_pair(game);
    assert_eq!(game.object_view(grave).zone, Zone::Exile);
}

#[test]
fn combat_damage_caps_selection_from_the_damaged_graveyard_and_rewards_only_actual_exiles() {
    let p = Player::P1;
    let mut root = scenario(p);
    let ooze = put(&mut root, p.other(), "Scavenging Ooze", Zone::Battlefield);
    let own = put(&mut root, p, "Forest", Zone::Graveyard);
    let rows = ["Hill Giant", "Island", "Opt", "Grizzly Bears", "Mountain"]
        .map(|name| put(&mut root, p.other(), name, Zone::Graveyard));
    let source = staged(&mut root, p, 8604, Zone::Hand);
    cast(&mut root, source, None);
    finish_resolution(&mut root);
    assert!(
        root.object_view(source)
            .keywords
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    attackers(&mut root, &[source]);
    reach_action(&mut root, target(rows[0]));
    assert_eq!(root.observe(p).players[p.other().index()].life, 16);
    reject(&mut root, target(own));
    let mut skip = root.clone();
    take(&mut skip, Action::FinishTargets);
    finish_resolution(&mut skip);
    assert_eq!(skip.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(skip.observe(p).players[p.index()].life, 20);
    assert!(
        rows.iter()
            .all(|id| skip.object_view(*id).zone == Zone::Graveyard)
    );

    for id in rows.iter().take(4) {
        take(&mut root, target(*id));
    }
    reject(&mut root, target(rows[4]));
    if root.legal_actions().contains(&Action::FinishTargets) {
        take(&mut root, Action::FinishTargets);
    }
    for absent in [None, Some(source), Some(rows[0]), Some(rows[1])] {
        let mut g = root.clone();
        if absent == Some(source) {
            let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
            g.state.players[p.index()].mana[1] = 1;
            cast(&mut g, bounce, Some(Target::Card(source)));
        } else if let Some(id) = absent {
            exile_one_in_response(&mut g, ooze, id);
        }
        finish_resolution(&mut g);
        let counters = if absent == Some(source) {
            0
        } else if absent == Some(rows[0]) {
            1
        } else {
            2
        };
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), counters);
        assert_eq!(
            g.observe(p).players[p.index()].life,
            if absent == Some(rows[1]) { 21 } else { 22 }
        );
        assert!(
            rows.iter()
                .take(4)
                .all(|id| g.object_view(*id).zone == Zone::Exile)
        );
        assert_eq!(g.object_view(rows[4]).zone, Zone::Graveyard);
        assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    }
}

#[test]
fn long_rest_counts_different_mana_values_and_only_an_actual_eighth_return_resets_life() {
    let p = Player::P0;
    let mut root = scenario(p);
    let spell = staged(&mut root, p, 8613, Zone::Hand);
    let duplicate = put(&mut root, p, "Mountain", Zone::Graveyard);
    let foreign = put(&mut root, p.other(), "Plains", Zone::Graveyard);
    let ooze = put(&mut root, p.other(), "Scavenging Ooze", Zone::Battlefield);
    let ordered = [
        "Forest",
        "Opt",
        "Grizzly Bears",
        "Cancel",
        "Hill Giant",
        "Serra Angel",
        "Shivan Dragon",
        "Meteor Golem",
    ]
    .map(|name| put(&mut root, p, name, Zone::Graveyard));
    root.state.players[p.index()].mana = [0, 0, 0, 0, 3, 8];
    take(&mut root, Action::AnnounceCast { card: spell });
    reject(&mut root, Action::ChooseX { value: 9 });
    for x in [0, 1, 7, 8] {
        let mut selected = root.clone();
        take(&mut selected, Action::ChooseX { value: x });
        for (idx, &id) in ordered.iter().take(x as usize).enumerate() {
            reject(&mut selected, target(foreign));
            reject(&mut selected, Action::FinishTargets);
            take(&mut selected, target(id));
            if idx == 0 && x > 1 {
                reject(&mut selected, target(duplicate));
            }
        }
        if selected.legal_actions().contains(&Action::FinishTargets) {
            take(&mut selected, Action::FinishTargets);
        }
        pay(&mut selected);
        for start in [11, 28] {
            for missing in [false, true] {
                if missing && x == 0 {
                    continue;
                }
                let mut g = selected.clone();
                g.state.players[p.index()].life = start;
                if missing {
                    exile_one_in_response(&mut g, ooze, ordered[0]);
                }
                finish_resolution(&mut g);
                let count = ordered
                    .iter()
                    .filter(|&&id| g.object_view(id).zone == Zone::Hand)
                    .count();
                assert_eq!(count, x as usize - usize::from(missing));
                assert_eq!(
                    g.object_view(spell).zone,
                    if x == 1 && missing {
                        Zone::Graveyard
                    } else {
                        Zone::Exile
                    }
                );
                assert_eq!(
                    g.observe(p.other()).players[p.index()].life,
                    if count == 8 { 20 } else { start }
                );
                assert_eq!(g.object_view(duplicate).zone, Zone::Graveyard);
                assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn orcus_uses_cast_x_for_both_entry_modes_and_only_returned_creatures_gain_haste() {
    let p = Player::P1;
    let mut root = scenario(p);
    let orcus = staged(&mut root, p, 8648, Zone::Hand);
    let left = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let right = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let ooze = put(&mut root, p.other(), "Scavenging Ooze", Zone::Battlefield);
    let one = put(&mut root, p, "Llanowar Elves", Zone::Graveyard);
    let two = put(&mut root, p, "Grizzly Bears", Zone::Graveyard);
    let third = put(&mut root, p, "Goblin Piker", Zone::Graveyard);
    let wrong = put(&mut root, p, "Forest", Zone::Graveyard);
    let outside = put(&mut root, p.other(), "Hill Giant", Zone::Graveyard);
    let zero: Vec<_> = (0..2)
        .map(|_| put(&mut root, p, "Marketback Walker", Zone::Graveyard))
        .collect();
    take(&mut root, Action::AnnounceCast { card: orcus });
    for x in [0, 1, 3] {
        let mut entry = root.clone();
        take(&mut entry, Action::ChooseX { value: x });
        pay(&mut entry);
        reach_action(&mut entry, Action::ChooseMode { mode: 0 });
        assert_eq!(entry.object_view(orcus).zone, Zone::Battlefield);
        assert!(
            entry
                .object_view(orcus)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
        );
        let mut shrink = entry.clone();
        take(&mut shrink, Action::ChooseMode { mode: 0 });
        finish_resolution(&mut shrink);
        assert_eq!(stats(&shrink, orcus), (5, 3));
        assert_eq!(
            shrink.observe(p).players[p.index()].life,
            20 - i128::from(x)
        );
        if x == 3 {
            assert_eq!(shrink.object_view(left).zone, Zone::Graveyard);
            assert_eq!(shrink.object_view(right).zone, Zone::Graveyard);
        } else {
            assert_eq!(stats(&shrink, left), (2 - i128::from(x), 2 - i128::from(x)));
            assert_eq!(
                stats(&shrink, right),
                (3 - i128::from(x), 3 - i128::from(x))
            );
        }
        take(&mut entry, Action::ChooseMode { mode: 1 });
        reject(&mut entry, target(wrong));
        reject(&mut entry, target(outside));
        if x == 0 {
            reject(&mut entry, target(zero[0]));
            finish_resolution(&mut entry);
            assert_eq!(entry.object_view(zero[0]).zone, Zone::Graveyard);
        } else if x == 1 {
            take(&mut entry, target(zero[0]));
            reject(&mut entry, target(zero[1]));
            finish_resolution(&mut entry);
            assert_eq!(entry.object_view(zero[1]).zone, Zone::Graveyard);
        } else {
            take(&mut entry, target(two));
            reject(&mut entry, target(third));
            take(&mut entry, target(one));
            if entry.legal_actions().contains(&Action::FinishTargets) {
                take(&mut entry, Action::FinishTargets);
            }
            for lost in [false, true] {
                let mut g = entry.clone();
                if lost {
                    exile_one_in_response(&mut g, ooze, two);
                }
                finish_resolution(&mut g);
                assert_eq!(g.object_view(one).zone, Zone::Battlefield);
                assert!(g.object_view(one).keywords.contains(Keywords::HASTE));
                assert_eq!(
                    g.object_view(two).zone,
                    if lost { Zone::Exile } else { Zone::Battlefield }
                );
                if !lost {
                    assert!(g.object_view(two).keywords.contains(Keywords::HASTE));
                }
                assert!(!g.object_view(left).keywords.contains(Keywords::HASTE));
                assert_eq!(g.observe(p).players[p.index()].life, 20);
                let next = g.state.turn + 1;
                reach(&mut g, |v| v.turn == next && v.step == Step::Main1);
                assert_eq!(g.object_view(one).zone, Zone::Battlefield);
                assert!(!g.object_view(one).keywords.contains(Keywords::HASTE));
            }
        }
    }
}
