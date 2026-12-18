//! Aura recipients, triggered mana and combat exceptions.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const D: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn wolves(g: &Game, number: usize) {
    let ids = g.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(ids.len(), number);
    for id in ids {
        let wolf = g.object_view(id);
        assert_eq!(wolf.card, Card::from_catalogue_id(5412));
        assert_eq!(stats(g, id), (2, 2));
        assert!(g.has_subtype(id, "Wolf"));
        assert_eq!(wolf.colors, 16);
        assert!(!wolf.tapped);
    }
}

#[test]
fn growth_doubles_only_plus_counters_at_aura_controllers_upkeep() {
    let mut g = scenario(P);
    let host = put(&mut g, D, "Bear Cub", Zone::Battlefield);
    let growth = put(&mut g, P, "Hydra's Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
    g.add_counter(host, CounterKind::Charge, 1);
    let mut away = g.clone();
    away.state.active = D;
    away.begin_step(Step::Upkeep);
    away.prepare_triggers();
    assert!(away.state.stack.is_empty());
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    g.add_counter(host, CounterKind::PlusOne, 2);
    let mut blink = g.clone();
    blink.move_object(host, Zone::Exile);
    blink.move_object(host, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(blink.counter_count(host, CounterKind::PlusOne), 0);
    g.move_object(growth, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 6);
    assert_eq!(g.counter_count(host, CounterKind::Charge), 1);
}

#[test]
fn mantle_makes_wolves_when_it_falls_off_but_not_on_exile_or_a_failed_cast() {
    let mut g = scenario(P);
    let host = put(&mut g, D, "Bear Cub", Zone::Battlefield);
    let mantle = put(&mut g, P, "Mantle of the Wolf", Zone::Hand);
    cast(&mut g, mantle, Some(Target::Card(host)));
    let mut fizzled = g.clone();
    fizzled.move_object(host, Zone::Exile);
    settle(&mut fizzled);
    assert_eq!(fizzled.object_view(mantle).zone, Zone::Graveyard);
    wolves(&fizzled, 0);
    settle(&mut g);
    assert_eq!(stats(&g, host), (6, 6));
    let mut exiled = g.clone();
    exiled.move_object(mantle, Zone::Exile);
    exiled.prepare_triggers();
    settle(&mut exiled);
    assert_eq!(stats(&exiled, host), (2, 2));
    wolves(&exiled, 0);
    let murder = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(mantle).zone, Zone::Graveyard);
    wolves(&g, 2);
    assert!(g.controlled_token_ids(D).next().is_none());
}

#[test]
fn blessing_fights_with_current_toughness_and_the_exact_last_recipient() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, D, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, P, "Warbriar Blessing", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    aim(&mut g, Target::Card(own));
    pay(&mut g);
    resolve(&mut g);
    assert_eq!(stats(&g, own), (2, 4));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(own).damage, 0);
    assert_eq!(decline.object_view(enemy).zone, Zone::Battlefield);
    aim(&mut g, Target::Card(enemy));
    let mut blink = g.clone();
    blink.move_object(own, Zone::Exile);
    blink.move_object(own, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(blink.object_view(enemy).zone, Zone::Battlefield);
    assert_eq!(blink.object_view(own).damage, 0);
    let mut removed = g.clone();
    removed.move_object(aura, Zone::Graveyard);
    settle(&mut removed);
    for id in [own, enemy] {
        assert_eq!(removed.object_view(id).zone, Zone::Graveyard);
    }
    settle(&mut g);
    assert_eq!(g.object_view(own).damage, 2);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn haven_credits_land_controller_and_may_be_sacrificed_outside_own_main_phase() {
    let mut g = scenario(P);
    let land = put(&mut g, D, "Island", Zone::Battlefield);
    let aura = put(&mut g, P, "Wolfwillow Haven", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(land)));
    settle(&mut g);
    let cost = [0, 0, 0, 0, 1, 4];
    g.state.players[P.index()].mana = cost;
    g.state.players[D.index()].mana = [0; 6];
    g.state.priority = D;
    branch(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.players[D.index()].mana, [0, 1, 0, 0, 1, 0]);
    assert_eq!(g.state.players[P.index()].mana, cost);
    assert!(g.state.stack.is_empty());
    let sacrifice = Action::Activate {
        card: aura,
        ability: 0,
        target: None,
        payment: cost,
        counter_payment: Counters::default(),
    };
    g.state.priority = P;
    g.state.active = D;
    reject(&mut g, sacrifice.clone());
    g.state.active = P;
    g.begin_step(Step::BeginCombat);
    branch(&mut g, sacrifice);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    wolves(&g, 0);
    settle(&mut g);
    wolves(&g, 1);
}

#[test]
fn awe_scries_two_privately_then_spares_only_the_current_enchantments_and_enchanted_sources() {
    let mut g = scenario(P);
    let normal = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enchanted = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let innate = put(&mut g, P, "Destiny Spinner", Zone::Battlefield);
    let growth = put(&mut g, P, "Hydra's Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(enchanted)));
    settle(&mut g);
    let spell = put(&mut g, P, "Inspire Awe", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    assert!(g.observe(D).library_choice.is_none());
    let cards = g.observe(P).library_choice.unwrap().remaining;
    assert_eq!(cards.len(), 2);
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: cards[0].id,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: cards[1].id,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(
        g.state.players[P.index()].library.first(),
        Some(&cards[0].id)
    );
    for remove in [false, true] {
        let mut combat = g.clone();
        if remove {
            combat.move_object(growth, Zone::Exile);
        }
        combat.begin_step(Step::BeginCombat);
        resolve(&mut combat);
        for card in [normal, enchanted, innate] {
            act(&mut combat, Action::Attack { card });
        }
        act(&mut combat, Action::FinishAttackers);
        resolve(&mut combat);
        act(&mut combat, Action::FinishBlockers);
        resolve(&mut combat);
        assert_eq!(
            combat.state.players[D.index()].life,
            if remove { 18 } else { 15 }
        );
    }
}

#[test]
fn growth_follows_its_last_bearer_through_type_loss_but_not_a_zone_change() {
    let mut g = scenario(P);
    let god = put(&mut g, P, "Heliod, Sun-Crowned", Zone::Battlefield);
    let daxos = put(&mut g, P, "Daxos, Blessed by the Sun", Zone::Battlefield);
    put(&mut g, P, "Nyxborn Courser", Zone::Battlefield);
    let original = g.object_ref(god);
    assert!(g.is_creature(god));
    let growth = put(&mut g, P, "Hydra's Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(god)));
    resolve(&mut g);
    assert_eq!(g.object_view(growth).attached_to, Some(original));
    assert_eq!(g.counter_count(god, CounterKind::PlusOne), 0);
    act(&mut g, Action::Pass);
    let bounce = put(&mut g, D, "Stern Dismissal", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(daxos)));
    resolve(&mut g);
    assert_eq!(g.object_view(daxos).zone, Zone::Hand);
    assert_eq!(g.object_view(growth).zone, Zone::Graveyard);
    assert_eq!(g.object_ref(god), original);
    assert!(!g.is_creature(god));

    let mut blink = g.clone();
    blink.move_object(god, Zone::Exile);
    blink.move_object(god, Zone::Battlefield);
    settle(&mut blink);
    assert_ne!(blink.object_ref(god), original);
    assert_eq!(blink.counter_count(god, CounterKind::PlusOne), 0);

    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.counter_count(god, CounterKind::PlusOne), 1);
}
