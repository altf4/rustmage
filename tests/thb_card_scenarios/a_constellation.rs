//! Constellation follows the controller of the entrant. Both Omens have a separate sacrifice cost.
use super::a_creatures::{activation, cleanup, passes, scry};
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn tokens(g: &Game, p: Player, factory: u16) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.card == Card::from_catalogue_id(factory)
        })
        .collect()
}

pub(super) fn soldiers(g: &Game, p: Player, n: usize) {
    let group = tokens(g, p, 5241);
    assert_eq!(group.len(), n);
    for token in group {
        assert_eq!((token.power, token.toughness, token.colors), (1, 1, 1));
        assert!(token.has_subtype("Human") && token.has_subtype("Soldier"));
        assert!(!token.tapped);
    }
}

fn constellation(g: &mut Game, p: Player) -> CardId {
    let enchantment = put(g, p, "Nyxborn Courser", Zone::Hand);
    cast(g, enchantment, None);
    passes(g);
    enchantment
}

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn each_omen_can_arrive_off_turn_and_sacrifice_itself_to_scry_two() {
    let p = Player::P1;
    for (name, sun, cost) in [
        ("Omen of the Sun", true, [1, 0, 0, 0, 0, 2]),
        ("Omen of the Sea", false, [0, 1, 0, 0, 0, 2]),
    ] {
        let mut g = scenario(p.other());
        let omen = put(&mut g, p, name, Zone::Hand);
        let below = put(&mut g, p, "Island", Zone::Library);
        let top = put(&mut g, p, "Shock", Zone::Library);
        act(&mut g, Action::Pass);
        cast(&mut g, omen, None);
        passes(&mut g);
        passes(&mut g);
        if sun {
            soldiers(&g, p, 2);
            assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 2);
        } else {
            let looked = scry(&mut g, p, 2);
            assert!(looked.contains(&top) && looked.contains(&below));
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
            branch(
                &mut g,
                Action::ArrangeLibrary {
                    card: top,
                    destination: LibraryDestination::Bottom,
                },
            );
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card: below,
                    destination: LibraryDestination::Top,
                },
            );
            assert_eq!(g.object_view(below).zone, Zone::Hand);
            assert_eq!(g.state.players[p.index()].library[0], top);
        }
        settle(&mut g);
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = cost;
        act(&mut g, activation(omen, 0));
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.object_view(omen).zone, Zone::Graveyard);
        passes(&mut g);
        let seen = scry(&mut g, p, 2);
        for card in seen {
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(!sun)
        );
    }
}

#[test]
fn archon_grants_only_its_own_pegasus_creatures_lifelink_and_makes_one_per_entry() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Sunmane Pegasus", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Sunmane Pegasus", Zone::Battlefield);
    let archon = put(&mut g, p, "Archon of Sun's Grace", Zone::Hand);
    cast(&mut g, archon, None);
    settle(&mut g);
    assert!(g.keywords(archon).contains(Keywords::FLYING));
    assert!(g.keywords(archon).contains(Keywords::LIFELINK));
    assert!(g.keywords(own).contains(Keywords::LIFELINK));
    assert!(!g.keywords(other).contains(Keywords::LIFELINK));
    let hostile = put(&mut g, p.other(), "Solid Footing", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, hostile, Some(Target::Card(own)));
    settle(&mut g);
    assert!(tokens(&g, p, 10345).is_empty());
    for count in 1..=2 {
        let entrant = constellation(&mut g, p);
        settle(&mut g);
        assert!(!g.keywords(entrant).contains(Keywords::LIFELINK));
        assert_eq!(tokens(&g, p, 10345).len(), count);
    }
    let created = tokens(&g, p, 10345);
    g.move_object(archon, Zone::Hand);
    assert!(!g.keywords(own).contains(Keywords::LIFELINK));
    for token in created {
        assert_eq!((token.power, token.toughness, token.colors), (2, 2, 1));
        assert!(token.has_subtype("Pegasus") && token.keywords.contains(Keywords::FLYING));
        assert!(token.keywords.contains(Keywords::LIFELINK));
        assert!(!g.keywords(token.id).contains(Keywords::LIFELINK));
    }
}

#[test]
fn constellation_grants_self_keywords_only_for_the_turn() {
    let p = Player::P1;
    for (name, keyword) in [
        ("Favored of Iroas", Keywords::DOUBLE_STRIKE),
        ("Triton Waverider", Keywords::FLYING),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let body = put(&mut g, p, "Bear Cub", Zone::Hand);
        cast(&mut g, body, None);
        settle(&mut g);
        assert!(!g.keywords(source).contains(keyword));
        let entrant = constellation(&mut g, p);
        settle(&mut g);
        assert!(g.keywords(source).contains(keyword), "{name}");
        assert!(!g.keywords(entrant).contains(keyword));
        cleanup(&mut g);
        assert!(!g.keywords(source).contains(keyword));
    }
}

#[test]
fn unicorn_must_tap_an_opposing_creature_but_wayfarer_can_boost_either_side() {
    let p = Player::P0;
    for (name, tap) in [("Captivating Unicorn", true), ("Pious Wayfarer", false)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let hostile = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let mine = constellation(&mut g, p);
        if tap {
            reject(&mut g, target(mine));
        } else {
            let mut friendly = g.clone();
            aim(&mut friendly, Target::Card(mine));
            settle(&mut friendly);
            assert_eq!(stats(&friendly, mine), (3, 5));
        }
        aim(&mut g, Target::Card(hostile));
        g.move_object(source, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.object_view(hostile).tapped, tap);
        assert_eq!(stats(&g, hostile), if tap { (2, 2) } else { (3, 3) });
        assert_eq!(stats(&g, mine), (2, 4));
        cleanup(&mut g);
        assert_eq!(stats(&g, hostile), (2, 2));
    }
}

#[test]
fn sage_mills_only_the_chosen_player_even_when_it_is_its_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Sage of Mysteries", Zone::Battlefield);
    constellation(&mut g, p);
    let mut short = g.clone();
    let cards = short.state.players[p.index()].library.clone();
    for &id in &cards[1..] {
        short.move_object(id, Zone::Exile);
    }
    aim(&mut short, Target::Player(p));
    settle(&mut short);
    assert_eq!(short.object_view(cards[0]).zone, Zone::Graveyard);
    assert!(short.state.players[p.index()].library.is_empty());
    assert_eq!(short.outcome(), None);
    for player in [p, p.other()] {
        let mut child = g.clone();
        let cards = child.state.players[player.index()].library.clone();
        aim(&mut child, Target::Player(player));
        settle(&mut child);
        assert_eq!(child.state.players[player.index()].library.len(), 6);
        assert_eq!(child.state.players[player.other().index()].library.len(), 8);
        for &id in &cards[6..] {
            assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn instructor_and_shoal_draw_before_the_private_discard_and_only_shoal_can_decline() {
    let p = Player::P1;
    for (name, optional) in [("Elite Instructor", false), ("Shoal Kraken", true)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        let kept = put(&mut g, p, "Bear Cub", Zone::Hand);
        let top = put(&mut g, p, "Shock", Zone::Library);
        cast(&mut g, source, None);
        passes(&mut g);
        if optional {
            assert!(g.state.stack.is_empty());
            constellation(&mut g, p);
        }
        passes(&mut g);
        if optional {
            let mut no = g.clone();
            branch(&mut no, Action::ChooseOptional { accept: false });
            settle(&mut no);
            assert_eq!(no.object_view(top).zone, Zone::Library);
            assert_eq!(no.object_view(kept).zone, Zone::Hand);
            act(&mut g, Action::ChooseOptional { accept: true });
        }
        assert_eq!(g.object_view(top).zone, Zone::Hand);
        assert!(!g.observe(p.other()).objects.iter().any(|o| o.id == top));
        assert!(g.legal_actions().contains(&Action::Discard { card: kept }));
        branch(&mut g, Action::Discard { card: top });
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        assert_eq!(g.object_view(kept).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn thaumaturge_keeps_constellation_through_a_second_copy_and_can_decline() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Protean Thaumaturge", Zone::Battlefield);
    let exact = g.object_ref(source);
    let hostile = put(&mut g, p.other(), "Vexing Gull", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for model in [hostile, bear] {
        constellation(&mut g, p);
        reject(&mut g, target(source));
        aim(&mut g, Target::Card(model));
        for blink in [false, true] {
            let mut gone = g.clone();
            gone.move_object(source, Zone::Exile);
            if blink {
                gone.move_object(source, Zone::Battlefield);
                assert_ne!(gone.object_ref(source), exact);
            }
            passes(&mut gone);
            reject(&mut gone, Action::ChooseOptional { accept: true });
            assert_eq!(gone.state.pending, Pending::Priority);
            assert_eq!(gone.object_view(source).name, "Protean Thaumaturge");
        }
        passes(&mut g);
        let before = g.object_view(source).card;
        let mut no = g.clone();
        act(&mut no, Action::ChooseOptional { accept: false });
        settle(&mut no);
        assert_eq!(no.object_view(source).card, before);
        branch(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(g.object_ref(source), exact);
        assert_eq!(g.object_view(source).name, g.object_view(model).name);
        assert_eq!(
            g.keywords(source).contains(Keywords::FLYING),
            model == hostile
        );
        assert_eq!(
            g.object_view(source)
                .copied_triggers
                .unwrap()
                .templates()
                .len(),
            1
        );
        cleanup(&mut g);
        assert_eq!(g.object_view(source).name, g.object_view(model).name);
        cleanup(&mut g);
        // Constellation persists through cleanup, but the next enchantment
        // creature must wait for our own main phase.
        for _ in 0..3 {
            if g.state.step == Step::Main1 {
                break;
            }
            passes(&mut g);
        }
        assert_eq!((g.state.active, g.state.step), (p, Step::Main1));
        g.state.players[p.index()].mana = [8; 6];
    }
}
