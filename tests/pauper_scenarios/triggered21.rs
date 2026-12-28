//! Persist from continuous and temporary grants, and optional recovery by owner.
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, resolve, start_step};
use crate::keywords::pass_pair;
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn scarecrows_gain_distinct_abilities_for_each_matching_color() {
    for (name, ally, kw) in [
        ("Rattleblaze Scarecrow", "Hill Giant", Keywords::HASTE),
        (
            "Wingrattle Scarecrow",
            "Thornwind Faeries",
            Keywords::FLYING,
        ),
    ] {
        let mut g = scenario(P);
        let scarecrow = play(&mut g, name);
        resolve(&mut g);
        assert!(!g.keywords(scarecrow).contains(kw));
        let color = put(&mut g, P, ally, Zone::Battlefield);
        put(&mut g, Q, "Walking Corpse", Zone::Battlefield);
        assert!(g.keywords(scarecrow).contains(kw));
        let mut missing = g.clone();
        missing.move_object(scarecrow, Zone::Graveyard);
        resolve(&mut missing);
        assert_eq!(missing.object_view(scarecrow).zone, Zone::Graveyard);
        let black = put(&mut g, P, "Walking Corpse", Zone::Battlefield);
        g.move_object(color, Zone::Hand);
        assert!(!g.keywords(scarecrow).contains(kw));
        let sweeper = put(&mut g, P, "Day of Judgment", Zone::Hand);
        cast(&mut g, sweeper, None);
        resolve(&mut g);
        assert_eq!(g.object_view(black).zone, Zone::Graveyard);
        assert!(g.on_battlefield(scarecrow));
        assert_eq!(g.counter_count(scarecrow, CounterKind::MinusOne), 1);
        put(&mut g, P, "Walking Corpse", Zone::Battlefield);
        g.move_object(scarecrow, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(g.object_view(scarecrow).zone, Zone::Graveyard);
    }
}

#[test]
fn skulkin_grants_persist_to_the_exact_white_creature_for_one_turn() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Antler Skulkin", Zone::Battlefield);
    let wrong = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    announce_activation(&mut g, source, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    choose_targets(&mut g, &[Target::Card(target)]);
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    resolve(&mut g);
    g.move_object(source, Zone::Graveyard);
    let mut next = g.clone();
    start_step(&mut next, Step::End);
    pass_pair(&mut next);
    next.move_object(target, Zone::Graveyard);
    resolve(&mut next);
    assert_eq!(next.object_view(target).zone, Zone::Graveyard);
    let mut blink = g.clone();
    blink.move_object(target, Zone::Exile);
    blink.move_object(target, Zone::Battlefield);
    blink.move_object(target, Zone::Graveyard);
    resolve(&mut blink);
    assert_eq!(blink.object_view(target).zone, Zone::Graveyard);
    g.move_object(target, Zone::Graveyard);
    resolve(&mut g);
    assert!(g.on_battlefield(target));
    assert_eq!(g.object_view(target).controller, Q);
    assert_eq!(g.counter_count(target, CounterKind::MinusOne), 1);
    assert_eq!(stats(&g, target), (3, 3));
}

#[test]
fn renewal_may_pay_for_the_exact_card_that_went_to_its_controllers_graveyard() {
    let mut g = scenario(P);
    let renewal = play(&mut g, "Angelic Renewal");
    resolve(&mut g);
    let creature = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, P, "Forest", Zone::Battlefield);
    g.change_controller(g.object_ref(foreign), P);
    g.change_controller(g.object_ref(creature), Q);
    g.move_object(foreign, Zone::Graveyard);
    assert!(g.state.pending_triggers.is_empty());
    g.move_object(creature, Zone::Graveyard);
    g.prepare_triggers();
    let mut stale = g.clone();
    stale.move_object(creature, Zone::Hand);
    stale.move_object(creature, Zone::Graveyard);
    pass_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    resolve(&mut declined);
    assert!(declined.on_battlefield(renewal));
    assert_eq!(declined.object_view(creature).zone, Zone::Graveyard);
    let object = g.object_ref(other);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    pass_pair(&mut stale);
    for game in [&mut g, &mut stale] {
        let object = game.object_ref(renewal);
        apply_raw_and_index(game, Action::ChooseAdditionalCost { object });
        act(game, Action::PayResolutionMana { payment: [0; 6] });
        resolve(game);
        assert_eq!(game.object_view(renewal).zone, Zone::Graveyard);
        assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    }
    assert_eq!(stale.object_view(creature).zone, Zone::Graveyard);
    assert!(g.on_battlefield(creature));
    assert_eq!(g.object_view(creature).controller, P);
    assert!(!g.object_view(creature).tapped);
}
