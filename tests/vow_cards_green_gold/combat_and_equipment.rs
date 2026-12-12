use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn both_equipment_cast_attach_and_requip_and_the_ripsaw_keeps_its_original_attacker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let armor = cast_card(&mut g, "Bramble Armor", None);
    select(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    finish(&mut g);
    assert_eq!(stats(&g, a), (4, 3));
    ability_on(&mut g, armor, 0, &[b]);
    finish(&mut g);
    assert_eq!(stats(&g, a), (2, 2));
    assert_eq!(stats(&g, b), (4, 3));
    let saw = enter(&mut g, "Spiked Ripsaw");
    ability_on(&mut g, saw, 0, &[a]);
    finish(&mut g);
    assert_eq!(stats(&g, a), (5, 5));
    let forest = put(&mut g, p, "Overgrown Tomb", Zone::Battlefield);
    attackers(&mut g, &[a]);
    g.move_object(saw, Zone::Graveyard);
    let object = g.object_ref(forest);
    select(&mut g, Action::Sacrifice { object });
    finish(&mut g);
    assert_eq!(g.object_view(forest).zone, Zone::Graveyard);
    assert!(g.keywords(a).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(b).contains(Keywords::TRAMPLE));
}
#[test]
fn both_auras_modify_creatures_and_natures_embrace_grants_a_land_its_own_mana_ability() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let n = g.state.players[p.index()].library.len();
    cast_card(&mut g, "Sheltering Boughs", Some(Target::Card(a)));
    finish(&mut g);
    assert_eq!(stats(&g, a), (3, 5));
    assert_eq!(g.state.players[p.index()].library.len(), n - 1);
    cast_card(&mut g, "Nature's Embrace", Some(Target::Card(a)));
    finish(&mut g);
    assert_eq!(stats(&g, a), (5, 7));
    let mountain = put(&mut g, p, "Mountain", Zone::Battlefield);
    let aura = cast_card(&mut g, "Nature's Embrace", Some(Target::Card(mountain)));
    finish(&mut g);
    let grantor = g.object_ref(aura);
    let mana = [0, 2, 0, 0, 0, 0];
    let before = g.state.players[p.index()].mana[1];
    act(
        &mut g,
        Action::TapGrantedMana {
            card: mountain,
            grantor,
            production: mana,
        },
    );
    assert_eq!(g.state.players[p.index()].mana[1], before + 2);
    assert!(g.object_view(mountain).tapped);
}
#[test]
fn packleader_observes_high_mana_cast_and_vanguard_counts_only_own_other_nontoken_humans() {
    let p = Player::P0;
    let mut g = scenario(p);
    let lone = enter(&mut g, "Ascendant Packleader");
    assert_eq!(g.counter_count(lone, CounterKind::PlusOne), 0);
    enter(&mut g, "Hill Giant");
    assert_eq!(g.counter_count(lone, CounterKind::PlusOne), 1);
    let second = enter(&mut g, "Ascendant Packleader");
    assert_eq!(g.counter_count(second, CounterKind::PlusOne), 1);
    put(&mut g, p, "Dawnhart Disciple", Zone::Battlefield);
    put(&mut g, p.other(), "Dawnhart Disciple", Zone::Battlefield);
    put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    let human_token = Card::from_name("@token/vow-red-human").unwrap();
    g.create_token_batch_capture(p, human_token, 1, false, None, true);
    finish(&mut g);
    let human = enter(&mut g, "Hamlet Vanguard");
    assert_eq!(g.counter_count(human, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, human), (5, 5));
    let murder = put(&mut g, p.other(), "Murder", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, murder, Some(Target::Card(human)));
    g.state.players[p.other().index()].mana = [0; 6];
    select(&mut g, Action::DeclineResolutionMana);
    finish(&mut g);
    assert!(g.on_battlefield(human));
    assert_eq!(g.object_view(murder).zone, Zone::Graveyard);
}
#[test]
fn infestation_mills_optionally_and_only_the_first_own_turn_creature_batch_creates_an_insect() {
    let p = Player::P0;
    let mut g = scenario(p);
    enter(&mut g, "Crawling Infestation");
    let bear = put(&mut g, p, "Bear Cub", Zone::Library);
    put(&mut g, p, "Grizzly Bears", Zone::Library);
    step(&mut g, Step::Upkeep);
    select(&mut g, Action::ChooseOptional { accept: true });
    finish(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, p, "Insect").len(), 1);
    let dead = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.move_object(dead, Zone::Graveyard);
    g.prepare_triggers();
    finish(&mut g);
    assert_eq!(tokens(&g, p, "Insect").len(), 1);
}
#[test]
fn howling_moon_buffs_wolves_and_packsong_pup_rechecks_its_other_wolf_and_uses_last_power() {
    let p = Player::P1;
    let mut g = scenario(p);
    let pup = enter(&mut g, "Packsong Pup");
    step(&mut g, Step::BeginCombat);
    finish(&mut g);
    assert_eq!(g.counter_count(pup, CounterKind::PlusOne), 0);
    g.state.step = Step::Main1;
    enter(&mut g, "Howling Moon");
    let opt = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, opt, Some(Target::Player(p)));
    finish(&mut g);
    let opt = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, opt, Some(Target::Player(p)));
    finish(&mut g);
    assert_eq!(tokens(&g, p, "Wolf").len(), 1);
    step(&mut g, Step::BeginCombat);
    select(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(pup),
        },
    );
    finish(&mut g);
    assert_eq!(g.counter_count(pup, CounterKind::PlusOne), 1);
    let power = stats(&g, pup).0;
    assert_eq!(power, 4);
    let before = g.state.players[p.index()].life;
    g.move_object(pup, Zone::Graveyard);
    g.prepare_triggers();
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, before + power);
    let mut kindred = scenario(p);
    enter(&mut kindred, "Howling Moon");
    let core = put(&mut kindred, p, "Firdoch Core", Zone::Battlefield);
    let opposing = put(&mut kindred, p.other(), "Firdoch Core", Zone::Battlefield);
    step(&mut kindred, Step::BeginCombat);
    reject(
        &mut kindred,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    select(
        &mut kindred,
        Action::ChooseTarget {
            target: Target::Card(core),
        },
    );
    finish(&mut kindred);
    assert!(!kindred.is_creature(core));
    activate(&mut kindred, core, 1);
    finish(&mut kindred);
    assert_eq!(stats(&kindred, core), (6, 6));
}
#[test]
fn taxidermist_tracks_four_creature_cards_and_can_pay_from_its_own_tap_ability() {
    let p = Player::P0;
    let mut g = scenario(p);
    let tax = enter(&mut g, "Reclusive Taxidermist");
    for _ in 0..3 {
        put(&mut g, p, "Bear Cub", Zone::Graveyard);
    }
    assert_eq!(stats(&g, tax), (1, 2));
    let fourth = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    assert_eq!(stats(&g, tax), (4, 4));
    g.move_object(fourth, Zone::Hand);
    assert_eq!(stats(&g, tax), (1, 2));
    g.state.objects[tax as usize].summoning_sick = false;
    g.state.players[p.index()].mana = [0; 6];
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: shock });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    choose(
        &mut g,
        |a| matches!(a,Action::ActivateMana{card,production,..}if *card==tax&&*production==[0,0,0,1,0,0]),
    );
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert!(g.object_view(tax).tapped);
}
