use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn disturb(g: &mut Game, id: CardId, payment: Mana) {
    let object = g.object_ref(id);
    act(
        g,
        Action::AnnounceDisturb {
            object,
            flash_surcharge: false,
        },
    );
    act(g, Action::PayCosts { payment });
}

// MID 217,-217,218,-218
#[test]
fn disturb_spirits_change_their_graveyard_rules_and_exile_on_their_back_faces() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dennick = enter(&mut g, "Dennick, Pious Apprentice");
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let revival = put(&mut g, p, "Dryad's Revival", Zone::Hand);
    assert!(g.keywords(dennick).contains(Keywords::LIFELINK));
    reject(&mut g, Action::AnnounceCast { card: revival });
    g.move_object(dennick, Zone::Graveyard);
    disturb(&mut g, dennick, [1, 1, 0, 0, 0, 2]);
    finish(&mut g);
    assert_eq!(g.object_view(dennick).name, "Dennick, Pious Apparition");
    assert!(g.keywords(dennick).contains(Keywords::FLYING));
    let mut to_mill = vec![];
    for _ in 0..2 {
        to_mill.push(put(&mut g, p, "Hill Giant", Zone::Library));
    }
    let keeper = enter(&mut g, "Devoted Grafkeeper");
    assert_eq!(tokens(&g, p, "Clue").len(), 1);
    for id in to_mill {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let rival = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let fly = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
    let spell = put(&mut g, p, "Dryad's Revival", Zone::Graveyard);
    flashback(&mut g, spell, &[bear], [0, 0, 0, 0, 1, 4]);
    select(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    finish(&mut g);
    assert!(g.object_view(rival).tapped);
    g.move_object(keeper, Zone::Graveyard);
    g.state.players[p.index()].mana = [8; 6];
    disturb(&mut g, keeper, [1, 1, 0, 0, 0, 1]);
    finish(&mut g);
    assert_eq!(g.object_view(keeper).name, "Departed Soulkeeper");
    assert!(g.keywords(keeper).contains(Keywords::FLYING));
    let mut combat = g.clone();
    combat.state.active = p.other();
    assert!(!combat.can_block_pair(keeper, rival));
    assert!(combat.can_block_pair(keeper, fly));
    for id in [keeper, dennick] {
        cast_card(&mut g, "Murder", Some(Target::Card(id)));
        finish(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

// MID 222,232
#[test]
fn sacrificing_another_creature_scries_gains_life_and_liesa_returns_its_exact_card_at_end_step() {
    let p = Player::P1;
    let mut g = scenario(p);
    let liesa = put(&mut g, p, "Liesa, Forgotten Archangel", Zone::Battlefield);
    let taker = put(&mut g, p, "Fleshtaker", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    cast_card(&mut g, "Murder", Some(Target::Card(enemy)));
    finish(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    assert!(
        g.keywords(liesa)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    act(
        &mut g,
        Action::AnnounceActivate {
            card: taker,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let selfref = g.object_ref(taker);
    reject(&mut g, Action::ChooseAdditionalCost { object: selfref });
    let paid = g.object_ref(bear);
    act(&mut g, Action::ChooseAdditionalCost { object: paid });
    pay(&mut g);
    let top = *g.state.players[p.index()].library.last().unwrap();
    select(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    finish(&mut g);
    assert_eq!(stats(&g, taker), (4, 4));
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    g.move_object(liesa, Zone::Hand);
    step(&mut g, Step::End);
    finish(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
}
