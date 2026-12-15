use crate::flows::{advance, attack, choose_targets, resolve};
use crate::{cast_named, next_turn, play, support::*};
use rustmage_core::{cards::*, engine::*};

#[test]
fn volley_hits_all_opposing_creatures_without_targeting() {
    let p = Player::P1;
    let mut g = scenario(p);
    let friend = put(&mut g, p, "Blisterspit Gremlin", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Blisterspit Gremlin", Zone::Battlefield);
    let protected = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.add_counter(protected, CounterKind::Hexproof, 1);
    play(&mut g, "Blazing Volley", None);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(protected).damage, 1);
    assert_eq!(g.object_view(friend).zone, Zone::Battlefield);
    assert_eq!(g.object_view(friend).damage, 0);
    assert_eq!(g.object_view(land).damage, 0);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 20));
}

#[test]
fn clash_requires_two_distinct_creatures_and_neither_fights_a_missing_opponent() {
    let p = Player::P0;
    for owner in [p, p.other()] {
        let mut g = scenario(p);
        let first = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
        let second = put(&mut g, owner, "Frenzied Raptor", Zone::Battlefield);
        let spell = put(&mut g, p, "Clash of Titans", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        choose_targets(&mut g, &[Target::Card(second)]);
        pay(&mut g);
        for (departing, remaining) in [(first, second), (second, first)] {
            let mut stale = g.clone();
            stale.move_object(departing, Zone::Exile);
            stale.move_object(departing, Zone::Battlefield);
            settle(&mut stale);
            assert_eq!(stale.object_view(remaining).damage, 0);
            assert_eq!(stale.object_view(departing).damage, 0);
        }
        settle(&mut g);
        assert_eq!(g.object_view(first).damage, 4);
        assert_eq!(g.object_view(second).damage, 1);
    }
}

#[test]
fn flame_spill_assigns_excess_to_the_current_controller_before_prevention() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    play(&mut g, "Shock", Some(Target::Card(enemy)));
    cast_named(&mut g, "Flame Spill", Some(Target::Card(enemy)));
    let mut protected = g.clone();
    protected.add_counter(enemy, CounterKind::Shield, 1);
    settle(&mut protected);
    assert_eq!(protected.object_view(enemy).zone, Zone::Battlefield);
    assert_eq!(protected.object_view(enemy).damage, 2);
    assert_eq!(protected.counter_count(enemy, CounterKind::Shield), 0);
    assert_eq!(protected.state.players[1].life, 19);
    let mut controlled = g.clone();
    controlled.change_controller(controlled.object_ref(enemy), p);
    settle(&mut controlled);
    assert_eq!(controlled.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(
        (
            controlled.state.players[0].life,
            controlled.state.players[1].life
        ),
        (19, 20)
    );
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 19));
}

#[test]
fn thunder_raptor_and_wolverine_recount_only_their_controllers_instant_and_sorcery_cards() {
    let p = Player::P1;
    let mut g = scenario(p);
    let wolverine = play(&mut g, "Spelleater Wolverine", None);
    assert_eq!(stats(&g, wolverine), (3, 2));
    let target = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    let first = put(&mut g, p, "Blazing Volley", Zone::Graveyard);
    let second = put(&mut g, p, "Shock", Zone::Graveyard);
    put(&mut g, p, "Gloom Pangolin", Zone::Graveyard);
    put(&mut g, p.other(), "Shock", Zone::Graveyard);
    assert!(!g.keywords(wolverine).contains(Keywords::DOUBLE_STRIKE));
    cast_named(
        &mut g,
        "Blitz of the Thunder-Raptor",
        Some(Target::Card(target)),
    );
    let mut reduced = g.clone();
    reduced.move_object(first, Zone::Exile);
    settle(&mut reduced);
    assert_eq!(reduced.object_view(target).damage, 1);
    assert!(
        !reduced
            .keywords(wolverine)
            .contains(Keywords::DOUBLE_STRIKE)
    );
    let added = put(&mut g, p, "Murder", Zone::Graveyard);
    assert!(g.keywords(wolverine).contains(Keywords::DOUBLE_STRIKE));
    g.move_object(added, Zone::Exile);
    assert!(!g.keywords(wolverine).contains(Keywords::DOUBLE_STRIKE));
    settle(&mut g);
    assert_eq!(g.object_view(target).damage, 2);
    assert!(g.keywords(wolverine).contains(Keywords::DOUBLE_STRIKE));
    g.change_controller(g.object_ref(wolverine), p.other());
    assert!(!g.keywords(wolverine).contains(Keywords::DOUBLE_STRIKE));
    g.change_controller(g.object_ref(wolverine), p);
    g.move_object(second, Zone::Hand);
    assert!(!g.keywords(wolverine).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn thunder_raptor_exiles_a_lethal_walker_or_a_later_death_even_after_zero_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mut lethal = g.clone();
    let walker = put(
        &mut lethal,
        p.other(),
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    lethal.add_counter(walker, CounterKind::Loyalty, 2);
    put(&mut lethal, p, "Blazing Volley", Zone::Graveyard);
    put(&mut lethal, p, "Shock", Zone::Graveyard);
    play(
        &mut lethal,
        "Blitz of the Thunder-Raptor",
        Some(Target::Card(walker)),
    );
    assert_eq!(lethal.object_view(walker).zone, Zone::Exile);

    let creature = put(&mut g, p, "Serrated Scorpion", Zone::Battlefield);
    play(
        &mut g,
        "Blitz of the Thunder-Raptor",
        Some(Target::Card(creature)),
    );
    assert_eq!(g.object_view(creature).damage, 0);
    let mut blinked = g.clone();
    blinked.move_object(creature, Zone::Exile);
    blinked.move_object(creature, Zone::Battlefield);
    play(&mut blinked, "Murder", Some(Target::Card(creature)));
    assert_eq!(blinked.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(blinked.state.players[1].life, 18);
    let mut expired = g.clone();
    next_turn(&mut expired);
    expired.state.players[1].mana = [0, 0, 2, 0, 0, 1];
    play(&mut expired, "Murder", Some(Target::Card(creature)));
    assert_eq!(expired.object_view(creature).zone, Zone::Graveyard);

    let rites = put(&mut g, p, "Village Rites", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: rites });
    let object = g.object_ref(creature);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    resolve(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn tentative_connection_discounts_once_for_live_menace_and_returns_the_creature_at_cleanup() {
    let p = Player::P0;
    let mut g = scenario(p);
    let our = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Cavern Whisperer", Zone::Battlefield);
    let card = put(&mut g, p, "Tentative Connection", Zone::Hand);
    g.state.objects[theirs as usize].tapped = true;
    let mut paid = g.clone();
    paid.state.players[0].mana = [0, 0, 0, 1, 0, 3];
    cast(&mut paid, card, Some(Target::Card(our)));
    assert_eq!(paid.state.players[0].mana, [0; 6]);
    settle(&mut paid);
    assert!(paid.keywords(our).contains(Keywords::HASTE));
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut g, Action::AnnounceCast { card });
    g.add_counter(our, CounterKind::Menace, 1);
    let mut multiple = g.clone();
    put(&mut multiple, p, "Cavern Whisperer", Zone::Battlefield);
    multiple.state.players[0].mana = [0; 6];
    reject(&mut multiple, Action::AnnounceCast { card });
    cast(&mut g, card, Some(Target::Card(theirs)));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.move_object(our, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(theirs).controller, p);
    assert!(!g.object_view(theirs).tapped);
    assert!(g.keywords(theirs).contains(Keywords::HASTE));
    attack(&mut g, theirs);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 16);
    next_turn(&mut g);
    assert_eq!(g.object_view(theirs).controller, p.other());
    assert!(!g.keywords(theirs).contains(Keywords::HASTE));
}
