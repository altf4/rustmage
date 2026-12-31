//! Support counts distinct targets, including opposing creatures. Shared fixtures for white and blue.
pub(super) use crate::{iko::branch, support::*};
pub(super) use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;

pub(super) fn named(g: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    spawn(
        g,
        owner,
        Card::from_name(name).unwrap_or_else(|| panic!("missing {name}")),
        zone,
    )
}

pub(super) fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn cast_from_hand(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let spell = named(g, g.actor().unwrap(), name, Zone::Hand);
    cast(g, spell, target);
    spell
}

pub(super) fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn finish_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

pub(super) fn pay_if_needed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

pub(super) fn order_triggers(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

pub(super) fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn entry_support_excludes_the_source_and_accepts_zero_or_distinct_creatures_up_to_the_limit() {
    for (name, limit, size, flying) in [
        ("Expedition Raptor", 2, (2, 2), true),
        ("Relief Captain", 3, (3, 2), false),
    ] {
        let mut g = scenario(P);
        let friends = [Q, P, P, Q].map(|p| put(&mut g, p, "Bear Cub", Zone::Battlefield));
        let source = cast_from_hand(&mut g, name, None);
        passes(&mut g);
        assert_eq!(stats(&g, source), size, "{name}");
        assert_eq!(g.keywords(source).contains(Keywords::FLYING), flying);
        reject(&mut g, target(source));

        let mut zero = g.clone();
        act(&mut zero, Action::FinishTargets);
        settle(&mut zero);
        assert!(friends.iter().all(|&id| stats(&zero, id) == (2, 2)));

        branch(&mut g, target(friends[0]));
        reject(&mut g, target(friends[0]));
        for &id in &friends[1..limit] {
            act(&mut g, target(id));
        }
        reject(&mut g, target(friends[limit]));
        finish_targets(&mut g);
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
        for (i, id) in friends.into_iter().enumerate() {
            assert_eq!(
                g.counter_count(id, CounterKind::PlusOne),
                u64::from(i < limit),
                "{name}"
            );
        }
    }
}

#[test]
fn shoulder_draws_with_zero_or_one_surviving_target_but_not_after_losing_all_targets() {
    let mut g = scenario(Q);
    let own = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let card = named(&mut g, Q, "Shoulder to Shoulder", Zone::Hand);
    let top = g.top_library_card(Q).unwrap();
    let mut zero = g.clone();
    announce(&mut zero, card, &[]);
    settle(&mut zero);
    assert_eq!(zero.object_view(top).zone, Zone::Hand);
    assert_eq!(stats(&zero, own), (2, 2));
    announce(&mut g, card, &[Target::Card(own), Target::Card(foe)]);
    g.move_object(own, Zone::Exile);
    g.move_object(own, Zone::Battlefield);
    let mut fizzled = g.clone();
    fizzled.move_object(foe, Zone::Graveyard);
    settle(&mut fizzled);
    assert_eq!(fizzled.top_library_card(Q), Some(top));
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(stats(&g, own), (2, 2));
    assert_eq!(stats(&g, foe), (4, 4));
}

#[test]
fn unity_untaps_only_friendly_counter_bearers_after_support_and_respects_stun() {
    let mut g = scenario(P);
    let [old, fresh, plain, stunned, foe] = [P, P, P, P, Q].map(|p| {
        let id = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.state.objects[id as usize].tapped = true;
        id
    });
    for id in [old, stunned] {
        g.add_counter(id, CounterKind::PlusOne, 1);
    }
    g.add_counter(stunned, CounterKind::Stun, 1);
    let card = named(&mut g, P, "Unity of Purpose", Zone::Hand);
    let mut zero = g.clone();
    announce(&mut zero, card, &[]);
    settle(&mut zero);
    assert!(!zero.object_view(old).tapped && zero.object_view(fresh).tapped);
    announce(&mut g, card, &[Target::Card(fresh), Target::Card(foe)]);
    let mut lost = g.clone();
    for id in [fresh, foe] {
        lost.move_object(id, Zone::Exile);
    }
    settle(&mut lost);
    assert!(lost.object_view(old).tapped);
    assert_eq!(lost.counter_count(stunned, CounterKind::Stun), 1);
    settle(&mut g);
    for id in [old, fresh, foe, stunned] {
        assert_eq!(stats(&g, id), (3, 3));
    }
    assert_eq!(g.counter_count(stunned, CounterKind::Stun), 0);
    assert!(!g.object_view(old).tapped && !g.object_view(fresh).tapped);
    for id in [foe, plain, stunned] {
        assert!(g.object_view(id).tapped);
    }
}

#[test]
fn steppe_glider_checks_for_a_plus_counter_twice_then_grants_both_keywords_until_cleanup() {
    let mut g = scenario(P);
    let glider = cast_from_hand(&mut g, "Steppe Glider", None);
    settle(&mut g);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let friend = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.add_counter(friend, CounterKind::Stun, 1);
    g.add_counter(foe, CounterKind::PlusOne, 1);
    let both = Keywords::FLYING.union(Keywords::VIGILANCE);
    assert!(g.keywords(glider).contains(both));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, activate(glider));
    reject(&mut g, target(friend));
    act(&mut g, target(foe));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut lost = g.clone();
    lost.pay_counters(foe, &Counters::of(CounterKind::PlusOne, 1));
    settle(&mut lost);
    assert_eq!(lost.keywords(foe), Keywords::NONE);
    settle(&mut g);
    assert!(g.keywords(foe).contains(both));
    g.finish_cleanup();
    assert_eq!(g.keywords(foe), Keywords::NONE);
    assert!(g.keywords(glider).contains(both));
}
