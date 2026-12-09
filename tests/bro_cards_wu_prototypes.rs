//! Each named prototype uses its chosen characteristics on the stack and battlefield.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
fn pass(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn proto(g: &mut Game, id: CardId) {
    act(
        g,
        Action::AnnouncePrototype {
            card: id,
            flash_surcharge: false,
        },
    );
    pay(g);
}
fn ability(id: CardId) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
#[test]
fn the_seven_named_prototypes_cast_as_either_size_and_reset_in_hand() {
    let p = Player::P0;
    for (name, pair, small, printed, mv) in [
        ("Autonomous Assembler", (4, 5), (2, 2), 5, 2),
        ("Combat Thresher", (3, 3), (1, 1), 6, 3),
        ("Steel Seraph", (5, 4), (3, 3), 6, 3),
        ("Arcane Proxy", (4, 3), (2, 1), 7, 3),
        ("Depth Charge Colossus", (9, 9), (6, 6), 9, 6),
        ("Hulking Metamorph", (7, 7), (3, 3), 9, 4),
        ("Spotter Thopter", (4, 5), (2, 3), 8, 4),
    ] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Hand);
        let before = g.snapshot();
        for alternate in [true, false] {
            if alternate {
                proto(&mut g, id);
            } else {
                cast(&mut g, id, None);
            }
            let spell = &g.spell_characteristics()[0];
            assert_eq!(
                spell.mana_value,
                if alternate { mv } else { printed },
                "{name}"
            );
            assert_eq!(spell.face == CastFace::Prototype, alternate);
            pass(&mut g);
            if name == "Hulking Metamorph"
                && g.legal_actions()
                    .contains(&Action::ChooseEntryCopy { object: None })
            {
                act(&mut g, Action::ChooseEntryCopy { object: None });
            }
            assert_eq!(
                stats(&g, id),
                if alternate { small } else { pair },
                "{name}"
            );
            if name == "Combat Thresher" {
                settle(&mut g);
                assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
                assert!(g.keywords(id).contains(Keywords::DOUBLE_STRIKE));
            }
            if name == "Spotter Thopter" {
                pass(&mut g);
                assert_eq!(
                    g.observe(p).library_choice.unwrap().remaining.len(),
                    if alternate { 2 } else { 4 }
                );
                assert!(g.observe(p.other()).library_choice.is_none());
            }
            g.move_object(id, Zone::Hand);
            assert_eq!(g.object_view(id).card.fixed_mana_value(), printed as u64);
            g.restore(&before).unwrap();
            assert_eq!(g.snapshot(), before);
        }
    }
}
#[test]
fn assembler_and_seraph_choose_controlled_recipients() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Autonomous Assembler", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Autonomous Assembler", Zone::Battlefield);
    let friendly = put(&mut g, p, "Autonomous Assembler", Zone::Battlefield);
    act(&mut g, ability(a));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(friendly, CounterKind::PlusOne), 1);
    put(&mut g, p, "Steel Seraph", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    pass(&mut g);
    act(&mut g, Action::ChooseKeyword { index: 2 });
    assert!(g.keywords(a).contains(Keywords::LIFELINK));
    g.finish_cleanup();
    assert!(!g.keywords(a).contains(Keywords::LIFELINK));
}
#[test]
fn metamorph_retains_the_chosen_size_and_colossus_only_untaps_by_effect() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let copy = put(&mut g, p, "Hulking Metamorph", Zone::Hand);
    proto(&mut g, copy);
    pass(&mut g);
    let object = g.object_ref(gear);
    act(
        &mut g,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    assert_eq!(stats(&g, copy), (3, 3));
    assert_eq!(g.object_view(copy).kinds & 17, 17);
    let c = put(&mut g, p, "Depth Charge Colossus", Zone::Battlefield);
    g.state.objects[c as usize].tapped = true;
    g.begin_step(Step::Untap);
    assert!(g.object_view(c).tapped);
    g.begin_step(Step::Main1);
    act(&mut g, ability(c));
    pay(&mut g);
    settle(&mut g);
    assert!(!g.object_view(c).tapped);
}
#[test]
fn arcane_proxy_only_offers_small_enough_spells_from_its_controllers_graveyard() {
    let p = Player::P0;
    let mut g = scenario(p);
    let cheap = put(&mut g, p, "Shock", Zone::Graveyard);
    let high = put(&mut g, p, "Corrupt", Zone::Graveyard);
    let foe = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let proxy = put(&mut g, p, "Arcane Proxy", Zone::Hand);
    proto(&mut g, proxy);
    pass(&mut g);
    for bad in [high, foe] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bad),
            },
        );
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(cheap),
        },
    );
    pass(&mut g);
    assert_eq!(g.object_view(cheap).zone, Zone::Exile);
    assert!(g.legal_actions().iter().any(|a| !matches!(a, Action::Pass)));
}
