//! Named counters and abilities that can only be activated during your upkeep.
use crate::flows::{apply_raw_and_index, choose_targets, start_step, tokens};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;
const SAPROLING: Card = Card::from_catalogue_id(6979);

fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn remove(card: CardId, kind: CounterKind, n: u64) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::of(kind, n),
    }
}
fn commit(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert!(!g.state.stack.is_empty());
}
fn upkeep(g: &mut Game, active: Player) {
    g.state.active = active;
    start_step(g, Step::Upkeep);
}

#[test]
fn fungi_accrue_spores_and_pay_for_tokens_damage_and_saproling_abilities() {
    for name in [
        "Thallid",
        "Thallid Shell-Dweller",
        "Thorn Thallid",
        "Thallid Devourer",
        "Deathspore Thallid",
        "Thallid Germinator",
        "Vitaspore Thallid",
        "Pallid Mycoderm",
    ] {
        let mut g = scenario(P);
        let card = ally(&mut g, name);
        let mut opponent = g.clone();
        upkeep(&mut opponent, Q);
        assert!(opponent.state.stack.is_empty());
        assert_eq!(
            g.keywords(card).contains(Keywords::DEFENDER),
            name == "Thallid Shell-Dweller"
        );
        g.add_counter(card, CounterKind::Spore, 2);
        let spend = remove(card, CounterKind::Spore, 3);
        reject(&mut g, spend.clone());
        upkeep(&mut g, P);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::Spore), 3, "{name}");
        reject(&mut g, remove(card, CounterKind::Spore, 2));
        apply_raw_and_index(&mut g, spend.clone());
        if name == "Thorn Thallid" {
            choose_targets(&mut g, &[Target::Player(Q)]);
        }
        commit(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::Spore), 0);
        assert!(tokens(&g, P, SAPROLING).is_empty());
        settle(&mut g);
        reject(&mut g, spend);
        if name == "Thorn Thallid" {
            assert_eq!(g.state.players[1].life, 19);
            assert!(tokens(&g, P, SAPROLING).is_empty());
            continue;
        }
        let [bud] = tokens(&g, P, SAPROLING).try_into().unwrap();
        assert_eq!(stats(&g, bud), (1, 1));
        assert!(!g.object_view(bud).tapped);
        if matches!(name, "Thallid" | "Thallid Shell-Dweller") {
            continue;
        }
        let bear = ally(&mut g, "Bear Cub");
        let changeling = ally(&mut g, "Woodland Changeling");
        let foreign = put(&mut g, Q, "Woodland Changeling", Zone::Battlefield);
        let before = stats(&g, card);
        apply_raw_and_index(&mut g, activate(card, 1));
        if !matches!(name, "Thallid Devourer" | "Pallid Mycoderm") {
            choose_targets(&mut g, &[Target::Card(bear)]);
        }
        for invalid in [bear, foreign] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let object = g.object_ref(bud);
        apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        commit(&mut g);
        assert!(tokens(&g, P, SAPROLING).is_empty());
        settle(&mut g);
        match name {
            "Thallid Devourer" => assert_eq!(stats(&g, card), (3, 4)),
            "Deathspore Thallid" => assert_eq!(stats(&g, bear), (1, 1)),
            "Thallid Germinator" => assert_eq!(stats(&g, bear), (3, 3)),
            "Vitaspore Thallid" => assert!(g.keywords(bear).contains(Keywords::HASTE)),
            "Pallid Mycoderm" => {
                assert_eq!(stats(&g, card), (3, 5));
                // A changeling is both types but gets the boost exactly once.
                assert_eq!(stats(&g, changeling), (3, 3));
                assert_eq!(stats(&g, foreign), (2, 2));
                assert_eq!(stats(&g, bear), (2, 2));
            }
            _ => unreachable!(),
        }
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, bear), (2, 2));
        assert_eq!(stats(&g, changeling), (2, 2));
        assert_eq!(stats(&g, card), before);
        assert!(!g.keywords(bear).contains(Keywords::HASTE));
    }
}

#[test]
fn ancient_grants_a_two_spore_activation_on_live_controlled_creatures() {
    let mut g = scenario(P);
    let ancient = ally(&mut g, "Sporoloth Ancient");
    let friend = ally(&mut g, "Bear Cub");
    let land = ally(&mut g, "Island");
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    upkeep(&mut g, P);
    settle(&mut g);
    assert_eq!(g.counter_count(ancient, CounterKind::Spore), 1);
    for id in [ancient, friend, land, foe] {
        g.add_counter(id, CounterKind::Spore, 1);
    }
    let grantor = g.object_ref(ancient);
    let action = |g: &Game, id| Action::AnnounceCreatureGrant {
        source: g.object_ref(id),
        grantor,
        ability: 0,
    };
    let friend_activation = action(&g, friend);
    reject(&mut g, friend_activation.clone());
    for id in [friend, land, foe] {
        g.add_counter(id, CounterKind::Spore, 1);
    }
    for id in [land, foe] {
        let invalid = action(&g, id);
        reject(&mut g, invalid);
    }
    let mut lost = g.clone();
    lost.move_object(ancient, Zone::Graveyard);
    reject(&mut lost, friend_activation);
    for source in [friend, ancient] {
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, action(&g, source));
        commit(&mut branch);
        assert_eq!(branch.counter_count(source, CounterKind::Spore), 0);
        let other = if source == friend { ancient } else { friend };
        assert_eq!(branch.counter_count(other, CounterKind::Spore), 2);
        branch.move_object(ancient, Zone::Graveyard);
        settle(&mut branch);
        let [bud] = tokens(&branch, P, SAPROLING).try_into().unwrap();
        assert_eq!(stats(&branch, bud), (1, 1));
        reject(&mut branch, action(&g, friend));
    }
}
#[test]
fn carrion_requires_a_death_at_each_end_step_and_pays_in_pairs() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let bird = ally(&mut g, "Osai Vultures");
        assert!(g.keywords(bird).contains(Keywords::FLYING));
        let mut quiet = g.clone();
        start_step(&mut quiet, Step::End);
        assert!(quiet.state.stack.is_empty());
        let spend = remove(bird, CounterKind::Carrion, 2);
        g.add_counter(bird, CounterKind::Carrion, 1);
        for _ in 0..2 {
            let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            g.move_object(creature, Zone::Graveyard);
        }
        start_step(&mut g, Step::End);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(g.counter_count(bird, CounterKind::Carrion), 2);
        if g.actor() != Some(P) {
            act(&mut g, Action::Pass);
        }
        apply_raw_and_index(&mut g, spend.clone());
        commit(&mut g);
        assert_eq!(g.counter_count(bird, CounterKind::Carrion), 0);
        settle(&mut g);
        assert_eq!(stats(&g, bird), (2, 2));
        if g.actor() != Some(P) {
            act(&mut g, Action::Pass);
        }
        reject(&mut g, spend);
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, bird), (1, 1));
    }
}

#[test]
fn javelin_entry_and_tap_cost_are_both_required() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Icatian Javelineers", Zone::Hand);
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::Javelin), 1);
    let spend = remove(card, CounterKind::Javelin, 1);
    reject(&mut g, spend.clone());
    g.state.objects[card as usize].summoning_sick = false;
    reject(&mut g, activate(card, 0));
    apply_raw_and_index(&mut g, spend.clone());
    choose_targets(&mut g, &[Target::Player(Q)]);
    commit(&mut g);
    assert!(g.object_view(card).tapped);
    assert_eq!(g.counter_count(card, CounterKind::Javelin), 0);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    g.untap_objects(&[card], untap_rules::UntapCause::Effect);
    reject(&mut g, spend);
}

#[test]
fn moneychanger_counts_credits_at_sacrifice_during_its_controllers_upkeep() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Icatian Moneychanger", Zone::Hand);
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::Credit), 3);
    assert_eq!(g.state.players[0].life, 17);
    let spend = activate(card, 0);
    reject(&mut g, spend.clone());
    let mut wrong = g.clone();
    upkeep(&mut wrong, Q);
    assert!(wrong.state.stack.is_empty());
    act(&mut wrong, Action::Pass);
    reject(&mut wrong, spend.clone());
    upkeep(&mut g, P);
    assert_eq!(g.state.stack.len(), 1);
    for wait in [false, true] {
        let mut branch = g.clone();
        if wait {
            settle(&mut branch);
        }
        let credits = if wait { 4 } else { 3 };
        assert_eq!(branch.counter_count(card, CounterKind::Credit), credits);
        apply_raw_and_index(&mut branch, spend.clone());
        commit(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[0].life, 17);
        settle(&mut branch);
        assert_eq!(branch.state.players[0].life, 17 + i128::from(credits));
    }
}

#[test]
fn augurs_sacrifice_only_during_the_controllers_upkeep() {
    for name in ["Aven Augur", "Emberwilde Augur", "Llanowar Augur"] {
        let mut g = scenario(P);
        let card = ally(&mut g, name);
        let target = ally(&mut g, "Bear Cub");
        let enemy = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
        let start = activate(card, 0);
        reject(&mut g, start.clone());
        let mut wrong = g.clone();
        upkeep(&mut wrong, Q);
        act(&mut wrong, Action::Pass);
        reject(&mut wrong, start.clone());
        upkeep(&mut g, P);
        apply_raw_and_index(&mut g, start);
        match name {
            "Aven Augur" => {
                assert!(g.keywords(card).contains(Keywords::FLYING));
                let mut none = g.clone();
                choose_targets(&mut none, &[]);
                commit(&mut none);
                settle(&mut none);
                assert_eq!(none.object_view(card).zone, Zone::Graveyard);
                assert!(none.on_battlefield(target));
                choose_targets(&mut g, &[Target::Card(target), Target::Card(enemy)]);
            }
            "Emberwilde Augur" => {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(target),
                    },
                );
                choose_targets(&mut g, &[Target::Player(Q)]);
            }
            _ => choose_targets(&mut g, &[Target::Card(target)]),
        }
        commit(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        settle(&mut g);
        match name {
            "Aven Augur" => {
                for id in [target, enemy] {
                    assert_eq!(g.object_view(id).zone, Zone::Hand);
                }
            }
            "Emberwilde Augur" => assert_eq!(g.state.players[1].life, 17),
            _ => {
                assert_eq!(stats(&g, target), (5, 5));
                assert!(g.keywords(target).contains(Keywords::TRAMPLE));
                g.begin_step(Step::Cleanup);
                g.finish_cleanup();
                assert_eq!(stats(&g, target), (2, 2));
                assert!(!g.keywords(target).contains(Keywords::TRAMPLE));
            }
        }
    }
}
