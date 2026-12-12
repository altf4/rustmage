use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 208
#[test]
fn wrenn_reveals_lands_deploys_them_tapped_and_leaves_a_treefolk_or_hand_size_emblem() {
    let p = Player::P1;
    let mut base = scenario(p);
    let wrenn = enter(&mut base, "Wrenn and Seven");
    assert_eq!(base.counter_count(wrenn, CounterKind::Loyalty), 5);
    for slot in 0..4 {
        let mut g = base.clone();
        match slot {
            0 => {
                let mut lands = vec![];
                let mut spells = vec![];
                for _ in 0..2 {
                    lands.push(put(&mut g, p, "Island", Zone::Library));
                    spells.push(put(&mut g, p, "Shock", Zone::Library));
                }
                activate(&mut g, wrenn, slot);
                resolve_one(&mut g);
                for &card in &lands {
                    if_legal(&mut g, Action::SelectLibrary { card });
                }
                if_legal(&mut g, Action::FinishLibrarySelection);
                finish(&mut g);
                for id in lands {
                    assert_eq!(g.object_view(id).zone, Zone::Hand);
                }
                for id in spells {
                    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
                }
            }
            1 => {
                let hand = put(&mut g, p, "Island", Zone::Hand);
                let object = g.object_ref(hand);
                activate(&mut g, wrenn, slot);
                select(&mut g, Action::SelectLand { object });
                if_legal(&mut g, Action::FinishLandSelection);
                finish(&mut g);
                assert!(g.on_battlefield(hand));
                assert!(g.object_view(hand).tapped);
            }
            2 => {
                put(&mut g, p, "Island", Zone::Battlefield);
                put(&mut g, p, "Forest", Zone::Battlefield);
                activate(&mut g, wrenn, slot);
                finish(&mut g);
                let tree = tokens(&g, p, "Treefolk")[0];
                assert_eq!(stats(&g, tree), (2, 2));
                assert!(g.keywords(tree).contains(Keywords::REACH));
            }
            _ => {
                g.add_counter(wrenn, CounterKind::Loyalty, 3);
                let land = put(&mut g, p, "Forest", Zone::Graveyard);
                let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
                let spell = put(&mut g, p, "Shock", Zone::Graveyard);
                activate(&mut g, wrenn, slot);
                finish(&mut g);
                for id in [land, bear, wrenn] {
                    assert_eq!(g.object_view(id).zone, Zone::Hand);
                }
                assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
                assert_eq!(g.maximum_hand_size(p), None);
            }
        }
    }
}

// MID 245
#[test]
fn teferi_reorients_by_controller_selects_a_card_and_grants_opposing_turn_untap_and_draw() {
    let p = Player::P0;
    let mut base = scenario(p);
    let walker = enter(&mut base, "Teferi, Who Slows the Sunset");
    assert_eq!(base.counter_count(walker, CounterKind::Loyalty), 4);
    let artifact = put(&mut base, p, "Swiftfoot Boots", Zone::Battlefield);
    let foe = put(&mut base, p.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut base, p, "Forest", Zone::Battlefield);
    base.state.objects[artifact as usize].tapped = true;
    base.state.objects[land as usize].tapped = true;
    let mut g = base.clone();
    ability_on(&mut g, walker, 0, &[artifact, foe, land]);
    finish(&mut g);
    assert!(!g.object_view(artifact).tapped);
    assert!(g.object_view(foe).tapped);
    assert!(!g.object_view(land).tapped);
    assert_eq!(g.state.players[p.index()].life, 22);
    let mut g = base.clone();
    let picked = put(&mut g, p, "Bear Cub", Zone::Library);
    activate(&mut g, walker, 1);
    select(&mut g, Action::SelectLibrary { card: picked });
    if_legal(&mut g, Action::FinishLibrarySelection);
    for _ in 0..2 {
        if g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::OrderLibraryBottom { .. }))
        {
            choose(&mut g, |a| matches!(a, Action::OrderLibraryBottom { .. }));
        }
    }
    finish(&mut g);
    assert_eq!(g.object_view(picked).zone, Zone::Hand);
    let mut g = base;
    g.add_counter(walker, CounterKind::Loyalty, 3);
    activate(&mut g, walker, 2);
    finish(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert!(!g.object_view(artifact).tapped);
    assert!(!g.object_view(land).tapped);
    let before = g.state.players[p.index()].cards_drawn_this_turn;
    assert_eq!(g.state.step, Step::Upkeep);
    resolve_one(&mut g);
    assert_eq!(g.state.step, Step::Draw);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 1);
}

// MID 211,-211
#[test]
fn arlinns_faces_grant_creature_flash_create_wolves_and_trade_planeswalker_type_for_combat() {
    let p = Player::P1;
    let mut base = scenario(p);
    let arlinn = enter(&mut base, "Arlinn, the Pack's Hope");
    assert_eq!(base.counter_count(arlinn, CounterKind::Loyalty), 4);
    assert_eq!(base.observe(p).day_night, Some(DayNight::Day));

    let mut wolves = base.clone();
    activate(&mut wolves, arlinn, 1);
    assert_eq!(wolves.counter_count(arlinn, CounterKind::Loyalty), 1);
    finish(&mut wolves);
    let pack = tokens(&wolves, p, "Wolf");
    assert_eq!(pack.len(), 2);
    for wolf in pack {
        assert_eq!(stats(&wolves, wolf), (2, 2));
    }

    let mut flash = base.clone();
    activate(&mut flash, arlinn, 0);
    finish(&mut flash);
    assert_eq!(flash.counter_count(arlinn, CounterKind::Loyalty), 5);
    flash.move_object(arlinn, Zone::Hand);
    let forests = [
        put(&mut flash, p, "Forest", Zone::Battlefield),
        put(&mut flash, p, "Forest", Zone::Battlefield),
    ];
    flash.finish_cleanup();
    assert_eq!(flash.state.active, p.other());
    step(&mut flash, Step::Main1);
    act(&mut flash, Action::Pass);
    for card in forests {
        act(&mut flash, Action::TapMana { card });
    }
    let bear = put(&mut flash, p, "Bear Cub", Zone::Hand);
    cast(&mut flash, bear, None);
    finish(&mut flash);
    assert_eq!(flash.counter_count(bear, CounterKind::PlusOne), 1);
    assert_eq!(stats(&flash, bear), (3, 3));

    base.become_day_night(DayNight::Night);
    assert_eq!(base.object_view(arlinn).name, "Arlinn, the Moon's Fury");
    assert_eq!(base.counter_count(arlinn, CounterKind::Loyalty), 4);
    let mut mana = base.clone();
    mana.state.players[p.index()].mana = [0; 6];
    activate(&mut mana, arlinn, 0);
    assert_eq!(mana.state.stack.len(), 1);
    assert_eq!(mana.state.players[p.index()].mana, [0; 6]);
    assert_eq!(mana.counter_count(arlinn, CounterKind::Loyalty), 6);
    finish(&mut mana);
    assert_eq!(mana.state.players[p.index()].mana, [0, 0, 0, 1, 1, 0]);

    activate(&mut base, arlinn, 1);
    assert_eq!(base.object_view(arlinn).kinds, 64);
    let mut stale = base.clone();
    stale.move_object(arlinn, Zone::Hand);
    finish(&mut stale);
    assert_eq!(stale.object_view(arlinn).zone, Zone::Hand);
    finish(&mut base);
    assert_eq!(base.object_view(arlinn).kinds, 1);
    assert!(base.object_view(arlinn).has_subtype("Werewolf"));
    assert_eq!(stats(&base, arlinn), (5, 5));
    let granted = Keywords::HASTE
        .union(Keywords::TRAMPLE)
        .union(Keywords::INDESTRUCTIBLE);
    assert!(base.keywords(arlinn).contains(granted));
    assert_eq!(base.counter_count(arlinn, CounterKind::Loyalty), 4);
    base.finish_cleanup();
    assert_eq!(base.object_view(arlinn).kinds, 64);
    assert!(base.object_view(arlinn).has_subtype("Arlinn"));
    assert!(!base.object_view(arlinn).has_subtype("Werewolf"));
    assert!(!base.keywords(arlinn).intersects(granted));
}
