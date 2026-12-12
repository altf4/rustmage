use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn survey_selects_two_tapped_lands_while_mulch_reveals_every_card_and_keeps_all_lands() {
    let p = Player::P0;
    let mut g = scenario(p);
    let forest = put(&mut g, p, "Forest", Zone::Library);
    let pool = put(&mut g, p, "Overgrown Tomb", Zone::Library);
    let bear = put(&mut g, p, "Bear Cub", Zone::Library);
    let opt = put(&mut g, p, "Opt", Zone::Library);
    cast_card(&mut g, "Mulch", None);
    resolve_one(&mut g);
    for card in [forest, pool] {
        if_legal(&mut g, Action::SelectLibrary { card });
    }
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    for id in [forest, pool] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    for id in [bear, opt] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let island = put(&mut g, p, "Island", Zone::Library);
    let wastes = put(&mut g, p, "Wastes", Zone::Library);
    cast_card(&mut g, "Cartographer's Survey", None);
    select(&mut g, Action::SelectLibrary { card: island });
    act(&mut g, Action::SelectLibrary { card: wastes });
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    for id in [island, wastes] {
        assert!(g.on_battlefield(id) && g.object_view(id).tapped);
    }
}
#[test]
fn dig_up_cleave_searches_an_unrevealed_creature_and_its_normal_cost_only_finds_a_basic_land() {
    let p = Player::P1;
    let mut base = scenario(p);
    let bear = put(&mut base, p, "Bear Cub", Zone::Library);
    let land = put(&mut base, p, "Swamp", Zone::Library);
    let spell = put(&mut base, p, "Dig Up", Zone::Hand);
    for cleave in [false, true] {
        let mut g = base.clone();
        if cleave {
            act(
                &mut g,
                Action::AnnounceCleave {
                    card: spell,
                    face: CastFace::Normal,
                    origin: PaidCastOrigin::Ordinary,
                    flash_surcharge: false,
                },
            );
            pay(&mut g);
        } else {
            cast(&mut g, spell, None);
        }
        resolve_one(&mut g);
        let target = if cleave {
            bear
        } else {
            reject(&mut g, Action::ChooseSearch { card: bear });
            land
        };
        act(&mut g, Action::ChooseSearch { card: target });
        if_legal(&mut g, Action::FinishSearch);
        finish(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Hand);
    }
}
#[test]
fn cemetery_prowler_links_different_graveyards_on_entry_and_attack_and_discounts_real_casts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let equipment = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Graveyard);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let wolf = cast_card(&mut g, "Cemetery Prowler", None);
    let object = g.object_ref(equipment);
    select(&mut g, Action::SelectResolutionExile { object });
    finish(&mut g);
    attackers(&mut g, &[wolf]);
    let object = g.object_ref(bear);
    select(&mut g, Action::SelectResolutionExile { object });
    finish(&mut g);
    assert!(!g.object_view(wolf).tapped);
    for id in [equipment, bear] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    g.state.step = Step::Main2;
    let target = put(&mut g, p, "Myr Convert", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    cast(&mut g, target, None);
    finish(&mut g);
    assert!(g.on_battlefield(target));
}
#[test]
fn colossus_lands_enter_tapped_and_its_fresh_draw_can_be_used_for_the_next_iteration() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Forest", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Hand);
    let next = put(&mut g, p, "Plains", Zone::Library);
    let giant = cast_card(&mut g, "Cultivator Colossus", None);
    let object = g.object_ref(land);
    select(&mut g, Action::PutHandLand { object });
    assert_eq!(g.object_view(next).zone, Zone::Hand);
    let object = g.object_ref(next);
    act(&mut g, Action::PutHandLand { object });
    if_legal(&mut g, Action::DeclineHandEntry);
    finish(&mut g);
    assert_eq!(stats(&g, giant), (3, 3));
    assert!(g.keywords(giant).contains(Keywords::TRAMPLE));
    assert!(g.object_view(land).tapped && g.object_view(next).tapped);
}
#[test]
fn hiveheart_shaman_excludes_shared_land_types_and_places_domain_counters_on_its_insect() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Overgrown Tomb", Zone::Battlefield);
    let swamp = put(&mut g, p, "Swamp", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    let shaman = enter(&mut g, "Hiveheart Shaman");
    attackers(&mut g, &[shaman]);
    select(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: swamp });
    act(&mut g, Action::ChooseSearch { card: island });
    if_legal(&mut g, Action::FinishSearch);
    finish(&mut g);
    assert!(g.on_battlefield(island));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: shaman,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    g.state.step = Step::Main2;
    activate(&mut g, shaman, 0);
    finish(&mut g);
    let bug = tokens(&g, p, "Insect")[0];
    assert_eq!(g.counter_count(bug, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, bug), (4, 4));
}
#[test]
fn piper_deploys_a_creature_untaps_for_wolves_and_its_back_selects_a_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = enter(&mut g, "Howlpack Piper");
    g.state.objects[id as usize].summoning_sick = false;
    for (name, tapped) in [("Sporeback Wolf", false), ("Bear Cub", true)] {
        let creature = put(&mut g, p, name, Zone::Hand);
        activate(&mut g, id, 0);
        let object = g.object_ref(creature);
        select(&mut g, Action::PutHandPermanent { object });
        finish(&mut g);
        assert!(g.on_battlefield(creature));
        assert_eq!(g.object_view(id).tapped, tapped);
    }
    let creature = put(&mut g, p, "Serra Angel", Zone::Library);
    g.become_day_night(DayNight::Night);
    g.prepare_triggers();
    select(&mut g, Action::SelectLibrary { card: creature });
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    assert_eq!(
        g.object_view(id).card,
        Card::from_name("Wildsong Howler").unwrap()
    );
    assert_eq!(g.object_view(creature).zone, Zone::Hand);
}
