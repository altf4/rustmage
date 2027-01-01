use crate::{
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn artisans_sorrow_scries_privately_after_attempting_destruction_on_a_legal_target() {
    for name in ["Ornithopter", "Glorious Anthem", "Darksteel Ingot"] {
        let mut g = scenario(Q);
        let object = put(&mut g, Q, name, Zone::Battlefield);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, P, "Artisan's Sorrow", Zone::Hand);
        let second = put(&mut g, P, "Island", Zone::Library);
        let top = put(&mut g, P, "Hill Giant", Zone::Library);
        act(&mut g, Action::Pass);
        g.state.players[0].mana = [0, 0, 0, 0, 1, 3];
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(bear));
        aim(&mut g, Target::Card(object));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        let mut stale = g.clone();
        stale.move_object(object, Zone::Exile);
        stale.move_object(object, Zone::Battlefield);
        settle(&mut stale);
        assert!(stale.observe(P).library_choice.is_none());
        assert_eq!(stale.top_library_card(P), Some(top));
        assert_eq!(stale.object_view(object).zone, Zone::Battlefield);

        passes(&mut g);
        assert_eq!(
            g.object_view(object).zone,
            if name == "Darksteel Ingot" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 2);
        assert!(g.observe(Q).library_choice.is_none());
        assert!(
            !g.observe(Q)
                .objects
                .iter()
                .any(|v| v.id == top || v.id == second)
        );
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: second,
                destination: LibraryDestination::Top,
            },
        );
        settle(&mut g);
        assert_eq!(g.top_library_card(P), Some(second));
        assert_eq!(g.state.players[0].library.first(), Some(&top));
    }
}

#[test]
fn battlemaster_gets_three_counters_once_per_cast_even_if_the_spell_is_countered() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Centaur Battlemaster", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 2, 3];
    cast(&mut g, hero, None);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(stats(&g, hero), (3, 3));
    assert!(g.has_subtype(hero, "Centaur") && g.has_subtype(hero, "Warrior"));
    let seeds = put(&mut g, P, "Seeds of Strength", Zone::Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 1, 0];
    announce(&mut g, seeds, &[Target::Card(hero); 3]);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 0);
    let mut countered = g.clone();
    act(&mut countered, Action::Pass);
    let answer = put(&mut countered, Q, "Counterspell", Zone::Hand);
    cast(&mut countered, answer, Some(Target::Spell(seeds)));
    settle(&mut countered);
    assert_eq!(countered.object_view(seeds).zone, Zone::Graveyard);
    assert_eq!(stats(&countered, hero), (6, 6));
    assert_eq!(countered.counter_count(hero, CounterKind::PlusOne), 3);

    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, hero), (6, 6));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (9, 9));
    g.finish_cleanup();
    assert_eq!(stats(&g, hero), (6, 6));
}

#[test]
fn battlemaster_ignores_opposing_spells_and_spell_copies_redirected_to_it() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Centaur Battlemaster", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(other)));
    let reversal = put(&mut g, P, "Narset's Reversal", Zone::Hand);
    cast(&mut g, reversal, Some(Target::Spell(growth)));
    passes(&mut g);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(hero),
        },
    );
    if g.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut g, Action::FinishStackTargets);
    }
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].is_copy);
    settle(&mut g);
    assert_eq!(stats(&g, hero), (6, 6));
    act(&mut g, Action::Pass);
    let spell = put(&mut g, Q, "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(hero)));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (9, 9));
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 0);
}

#[test]
fn hunt_the_hunter_requires_both_green_targets_and_pumps_before_fighting() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Hunt the Hunter", Zone::Hand);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let red = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.players[0].mana = ManaCost::GREEN.colored;
    reject(&mut g, Action::AnnounceCast { card });
    let theirs = put(&mut g, Q, "Centaur Courser", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(red));
    reject(&mut g, target(theirs));
    branch(&mut g, target(ours));
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(other));
    reject(&mut g, target(ours));
    aim(&mut g, Target::Card(theirs));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);

    for (lost, controller) in [(ours, Q), (theirs, P)] {
        let mut invalid = g.clone();
        invalid.change_controller(invalid.object_ref(lost), controller);
        settle(&mut invalid);
        assert_eq!(
            stats(&invalid, ours),
            if lost == theirs { (4, 4) } else { (2, 2) }
        );
        assert_eq!(invalid.object_view(ours).damage, 0);
        assert_eq!(invalid.object_view(theirs).damage, 0);
        assert_eq!(invalid.object_view(theirs).zone, Zone::Battlefield);
    }
    settle(&mut g);
    assert_eq!(stats(&g, ours), (4, 4));
    assert_eq!(g.object_view(ours).damage, 3);
    assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert_eq!(stats(&g, ours), (2, 2));
    assert_eq!(g.object_view(ours).damage, 0);
}

#[test]
fn nyleas_presence_draws_on_entry_and_gives_the_land_controller_all_five_mana_types() {
    let mut g = scenario(P);
    let cave = put(&mut g, Q, "Hidden Courtyard", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut g, P, "Nylea's Presence", Zone::Hand);
    let top = g.top_library_card(P).unwrap();
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target(bear));
    aim(&mut g, Target::Card(cave));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(cave, Zone::Exile);
    stale.move_object(cave, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(stale.top_library_card(P), Some(top));
    passes(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(cave)));
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.top_library_card(P), Some(top));
    let mut removed = g.clone();
    removed.move_object(aura, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.object_view(top).zone, Zone::Hand);
    assert!(!removed.has_subtype(cave, "Forest"));
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert!(g.has_subtype(cave, "Cave"));
    assert!(!g.object_view(cave).card.is_basic_land());
    for kind in BasicLandType::ALL {
        assert!(g.has_subtype(cave, kind.name()));
    }
    assert_eq!(
        g.stat_value(StatValue::ControllerDomain, g.object_ref(cave), Q),
        5
    );

    g.state.active = Q;
    g.give_priority();
    let menu = g.legal_actions();
    assert!(menu.contains(&Action::AnnounceActivate {
        card: cave,
        ability: 1,
        counter_payment: Counters::default()
    }));
    assert!(menu.contains(&Action::TapMana { card: cave }));
    for color in [
        ChoiceColor::Blue,
        ChoiceColor::Black,
        ChoiceColor::Red,
        ChoiceColor::Green,
    ] {
        let production = ManaCost::with_symbols(0, &[color]).colored;
        assert!(menu.contains(&Action::TapGrantedMana {
            card: cave,
            grantor: g.object_ref(cave),
            production
        }));
    }
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    let announce = Action::AnnounceCast { card: shock };
    g.state.players[1].mana = [0; 6];
    let mut unfunded = g.clone();
    unfunded.move_object(aura, Zone::Graveyard);
    reject(&mut unfunded, announce.clone());
    branch(&mut g, announce);
    aim(&mut g, Target::Player(P));
    let tap = Action::TapGrantedMana {
        card: cave,
        grantor: g.object_ref(cave),
        production: ManaCost::RED.colored,
    };
    branch(&mut g, tap);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(cave).tapped);
    assert_eq!(g.state.players[0].life, 18);
}
