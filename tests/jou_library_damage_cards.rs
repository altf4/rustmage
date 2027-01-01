use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn resolve_one(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn enter_triggers_count_current_controlled_land_subtypes_including_nonbasics() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(victim), P);
    put(&mut g, Q, "Plains", Zone::Battlefield);
    put(&mut g, Q, "Mountain", Zone::Battlefield);
    let colossus = put(&mut g, P, "Quarry Colossus", Zone::Hand);
    let dragon = put(&mut g, P, "Spawn of Thraxes", Zone::Hand);
    cast(&mut g, colossus, None);
    resolve_one(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    put(&mut g, P, "Prairie Stream", Zone::Battlefield);
    put(&mut g, P, "Plains", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, colossus), (5, 6));
    assert_eq!(
        g.state.players[Q.index()].library.iter().rev().nth(2),
        Some(&victim)
    );
    cast(&mut g, dragon, None);
    resolve_one(&mut g);
    assert_eq!(stats(&g, dragon), (5, 5));
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    let mut creature = g.clone();
    act(
        &mut creature,
        Action::ChooseTarget {
            target: Target::Card(colossus),
        },
    );
    settle(&mut creature);
    assert_eq!(creature.state.objects[colossus as usize].damage, 0);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    put(&mut g, P, "Cinder Glade", Zone::Battlefield);
    put(&mut g, P, "Mountain", Zone::Battlefield);
    g.move_object(dragon, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
}

#[test]
fn spite_counts_only_our_spell_cards_then_scries_unless_the_creature_is_illegal() {
    for spells in [false, true] {
        let mut g = scenario(P);
        let victim = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
        put(&mut g, P, "Bear Cub", Zone::Graveyard);
        put(&mut g, Q, "Shock", Zone::Graveyard);
        let spell = put(&mut g, P, "Spite of Mogis", Zone::Hand);
        let top = put(&mut g, P, "Opt", Zone::Library);
        cast(&mut g, spell, Some(Target::Card(victim)));
        let mut missed = g.clone();
        missed.move_object(victim, Zone::Hand);
        settle(&mut missed);
        assert_eq!(missed.state.players[P.index()].library.last(), Some(&top));
        if spells {
            put(&mut g, P, "Shock", Zone::Graveyard);
            put(&mut g, P, "Divination", Zone::Graveyard);
        }
        resolve_one(&mut g);
        assert_eq!(
            g.state.objects[victim as usize].damage,
            if spells { 2 } else { 0 }
        );
        act(
            &mut g,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].library.first(), Some(&top));
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn starfall_hits_the_current_controller_of_an_enchantment_even_on_lethal_damage() {
    for (name, life) in [("Gnarled Scarhide", 17), ("Bear Cub", 20)] {
        let mut g = scenario(P);
        let creature = put(&mut g, Q, name, Zone::Battlefield);
        let spell = put(&mut g, P, "Starfall", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(creature)));
        g.change_controller(g.object_ref(creature), P);
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(g.state.players[P.index()].life, life);
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}

#[test]
fn signs_draws_the_revealed_card_while_riddle_leaves_it_in_place() {
    for (name, draw) in [
        ("Interpret the Signs", true),
        ("Riddle of Lightning", false),
    ] {
        let mut g = scenario(P);
        let low = put(&mut g, P, "Island", Zone::Library);
        let chosen = put(&mut g, P, "Quarry Colossus", Zone::Library);
        let high = put(&mut g, P, "Forest", Zone::Library);
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, (!draw).then_some(Target::Player(Q)));
        resolve_one(&mut g);
        for (card, destination) in [
            (chosen, LibraryDestination::Top),
            (high, LibraryDestination::Bottom),
            (low, LibraryDestination::Bottom),
        ] {
            assert!(g.observe(Q).last_library_reveal.is_none());
            assert!(g.observe(Q).zone_reveals.is_empty());
            act(&mut g, Action::ArrangeLibrary { card, destination });
        }
        settle(&mut g);
        let view = g.observe(Q);
        let seen = Card::from_name("Quarry Colossus").unwrap();
        assert_eq!(view.last_library_reveal.unwrap().revealed.card, seen);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            if draw { 7 } else { 0 }
        );
        assert_eq!(g.state.players[Q.index()].life, if draw { 20 } else { 13 });
        if draw {
            assert_eq!(g.object_view(chosen).zone, Zone::Hand);
            assert!(view.known_hand.contains(&g.object_ref(chosen)));
        } else {
            assert_eq!(g.state.players[P.index()].library.last(), Some(&chosen));
            assert_eq!(view.known_library_top[P.index()].unwrap().card, seen);
        }
    }
}
