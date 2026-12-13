use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn next_main(g: &mut Game, player: Player) {
    let turn = g.state.turn;
    for _ in 0..128 {
        if g.state.turn > turn
            && g.state.active == player
            && g.state.step == Step::Main1
            && g.state.pending == Pending::Priority
            && g.actor() == Some(player)
        {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("expected a later main phase");
}

fn forecast(g: &mut Game, p: Player, card: CardId) -> Action {
    let reference = g.object_ref(card);
    act(g, Action::AnnounceForetell { object: reference });
    act(
        g,
        Action::PayForetell {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    let exiled = g.object_ref(card);
    assert_ne!(reference, exiled);
    assert!(
        g.observe(p)
            .foretold_cards
            .iter()
            .any(|mark| mark.object == Some(exiled))
    );
    assert!(
        g.observe(p.other())
            .foretold_cards
            .iter()
            .any(|mark| mark.owner == p && mark.object.is_none())
    );
    Action::AnnounceForetold {
        object: exiled,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn printed_foretell_prices_require_the_later_turn_and_commit_the_specified_mana() {
    for (name, payment, targeted) in [
        ("Doomskar", [2, 0, 0, 0, 0, 1], false),
        ("Doomskar Oracle", [1, 0, 0, 0, 0, 0], false),
        ("Gods' Hall Guardian", [1, 0, 0, 0, 0, 3], false),
        ("Iron Verdict", [1, 0, 0, 0, 0, 0], true),
        ("Kaya's Onslaught", [1, 0, 0, 0, 0, 0], true),
        ("Starnheim Unleashed", [1, 0, 0, 0, 0, 4], false),
        ("Warhorn Blast", [1, 0, 0, 0, 0, 2], false),
        ("Augury Raven", [0, 1, 0, 0, 0, 1], false),
        ("Behold the Multiverse", [0, 1, 0, 0, 0, 1], false),
        ("Depart the Realm", [0, 1, 0, 0, 0, 0], true),
        ("Cosmos Charger", [0, 1, 0, 0, 0, 2], false),
        ("Glorious Protector", [1, 0, 0, 0, 0, 2], false),
        ("Shepherd of the Cosmos", [1, 0, 0, 0, 0, 3], false),
        ("Alrund's Epiphany", [0, 2, 0, 0, 0, 4], false),
        ("Mystic Reflection", [0, 1, 0, 0, 0, 0], true),
        ("Ravenform", [0, 1, 0, 0, 0, 0], true),
        ("Saw It Coming", [0, 1, 0, 0, 0, 1], true),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        let later = forecast(&mut g, p, card);
        reject(&mut g, later.clone());
        next_main(&mut g, p);
        let target = if name == "Saw It Coming" {
            g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
            let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
            cast(&mut g, bear, None);
            Target::Spell(bear)
        } else {
            let creature = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
            g.state.objects[creature as usize].tapped = true;
            Target::Card(creature)
        };
        g.state.players[p.index()].mana = payment;
        let mut short = g.clone();
        short.state.players[p.index()].mana[if payment[0] > 0 { 0 } else { 1 }] = 0;
        reject(&mut short, later.clone());
        act(&mut g, later);
        if name == "Starnheim Unleashed" {
            reject(&mut g, Action::ChooseX { value: 3 });
            act(&mut g, Action::ChooseX { value: 2 });
        }
        if targeted {
            act(&mut g, Action::ChooseTarget { target });
        }
        pay(&mut g);
        let packet = g.state.stack.last().unwrap();
        let receipt = packet.cast.unwrap();
        assert_eq!(
            (receipt.method, receipt.payment, receipt.was_foretold),
            (CastMethod::Foretell, payment, true),
            "{name}"
        );
        match name {
            "Starnheim Unleashed" => {
                settle(&mut g);
                let angels: Vec<_> = g
                    .observe(p)
                    .objects
                    .into_iter()
                    .filter(|o| o.is_token() && o.controller == p && o.has_subtype("Angel"))
                    .collect();
                assert_eq!(angels.len(), 2);
                assert!(angels.iter().all(|o| {
                    o.has_subtype("Warrior")
                        && o.colors == 1
                        && (o.power, o.toughness) == (4, 4)
                        && o.keywords
                            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
                }));
            }
            "Gods' Hall Guardian" | "Augury Raven" => {
                settle(&mut g);
                let creature = g.object_view(card);
                let (stats, keyword) = if name == "Augury Raven" {
                    ((3, 3), Keywords::FLYING)
                } else {
                    ((3, 6), Keywords::VIGILANCE)
                };
                assert_eq!((creature.power, creature.toughness), stats);
                assert!(creature.keywords.contains(keyword));
            }
            "Iron Verdict" => {
                settle(&mut g);
                let Target::Card(id) = target else {
                    unreachable!()
                };
                assert_eq!(g.object_view(id).damage, 5);
            }
            "Saw It Coming" => {
                settle(&mut g);
                let Target::Spell(id) = target else {
                    unreachable!()
                };
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
            _ => {}
        }
    }
}

#[test]
fn destroy_all_spares_indestructible_and_the_normal_angel_spell_makes_one() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let survivor = put(&mut g, p.other(), "Darksteel Colossus", Zone::Battlefield);
    let equipment = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let sweeper = put(&mut g, p, "Doomskar", Zone::Hand);
    cast(&mut g, sweeper, None);
    settle(&mut g);
    for id in [mine, theirs] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    for id in [survivor, equipment] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
    let make = put(&mut g, p, "Starnheim Unleashed", Zone::Hand);
    cast(&mut g, make, None);
    settle(&mut g);
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .filter(|o| o.is_token() && o.has_subtype("Angel") && o.zone == Zone::Battlefield)
            .count(),
        1
    );
}

#[test]
fn onslaught_blast_and_verdict_use_current_targets_and_only_the_announced_team() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let verdict = put(&mut g, p, "Iron Verdict", Zone::Hand);
    let shot = Action::AnnounceCast { card: verdict };
    reject(&mut g, shot);
    let strike = put(&mut g, p, "Kaya's Onslaught", Zone::Hand);
    cast(&mut g, strike, Some(Target::Card(ally)));
    settle(&mut g);
    let blast = put(&mut g, p, "Warhorn Blast", Zone::Hand);
    cast(&mut g, blast, None);
    settle(&mut g);
    let later = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(
        (g.object_view(ally).power, g.object_view(ally).toughness),
        (5, 4)
    );
    assert!(
        g.object_view(ally)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert_eq!(g.object_view(enemy).power, 3);
    assert_eq!(g.object_view(later).power, 2);
    next_main(&mut g, p.other());
    assert_eq!(
        (g.object_view(ally).power, g.object_view(ally).toughness),
        (2, 2)
    );
    assert!(
        !g.object_view(ally)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
}

#[test]
fn ravenform_rewards_the_last_controller_and_depart_returns_property_to_its_owner() {
    let p = Player::P1;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let original = g.object_ref(gear);
    g.record_control(original, p.other(), None);
    let blue = put(&mut g, p, "Ravenform", Zone::Hand);
    let bounce = put(&mut g, p, "Depart the Realm", Zone::Hand);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let mut returning = g.clone();
    act(&mut returning, Action::AnnounceCast { card: bounce });
    reject(
        &mut returning,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(
        &mut returning,
        Action::ChooseTarget {
            target: Target::Card(gear),
        },
    );
    pay(&mut returning);
    settle(&mut returning);
    assert_eq!(
        (
            returning.object_view(gear).zone,
            returning.object_view(gear).owner
        ),
        (Zone::Hand, p)
    );
    cast(&mut g, blue, Some(Target::Card(gear)));
    settle(&mut g);
    assert_eq!(g.object_view(gear).zone, Zone::Exile);
    let bird = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token() && o.has_subtype("Bird"))
        .unwrap();
    assert_eq!(
        (bird.controller, bird.colors, bird.power, bird.toughness),
        (p.other(), 2, 1, 1)
    );
    assert!(bird.keywords.contains(Keywords::FLYING));
}

#[test]
fn behold_scry_choices_precede_its_two_draws_and_remain_private() {
    let p = Player::P1;
    let mut g = scenario(p);
    let third = put(&mut g, p, "Mountain", Zone::Library);
    let second = put(&mut g, p, "Island", Zone::Library);
    let top = put(&mut g, p, "Plains", Zone::Library);
    let spell = put(&mut g, p, "Behold the Multiverse", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 2);
    assert!(g.observe(p.other()).library_choice.is_none());
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: second,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    for id in [second, third] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(g.state.players[p.index()].library.first(), Some(&top));
}
