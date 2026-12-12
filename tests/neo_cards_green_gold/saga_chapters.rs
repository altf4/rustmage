use crate::support::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn until(g: &mut Game, action: Action) {
    for _ in 0..14 {
        if g.legal_actions().contains(&action) {
            act(g, action);
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("expected {action:?} while {:?}", g.state.pending);
}
fn finish_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn next_chapter(g: &mut Game, saga: CardId) {
    let before = g.counter_count(saga, CounterKind::Lore);
    g.begin_step(Step::Main1);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), before + 1);
    g.prepare_triggers();
}

#[test]
fn dragon_kami_chapter_exiles_privately_and_egg_free_casts_only_the_owned_hatching_card() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(
        &mut g,
        p,
        "The Dragon-Kami Reborn // Dragon-Kami's Egg",
        Zone::Hand,
    );
    let creature = put(&mut g, p, "Hill Giant", Zone::Library);
    cast(&mut g, spell, None);
    until(&mut g, Action::SelectLibrary { card: creature });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    while g
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::OrderLibraryBottom { .. }))
    {
        choose(&mut g, |a| matches!(a, Action::OrderLibraryBottom { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    let object = g.object_ref(creature);
    for viewer in [p, p.other()] {
        let obs = g.observe(viewer);
        let markers = &obs.face_down_exile_counters;
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].object, (viewer == p).then_some(object));
        assert_eq!(markers[0].counters, Counters::of(CounterKind::Hatching, 1));
    }
    g.state.objects[spell as usize].counters.lore = 2;
    next_chapter(&mut g, spell);
    settle(&mut g);
    assert!(g.is_transformed(spell));
    let dragon = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let removal = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(dragon)));
    until(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn hidetsugu_destroys_small_nonlands_exiles_both_graveyards_and_returns_as_the_vessel() {
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    let large = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let old = put(&mut g, p, "Shivan Dragon", Zone::Graveyard);
    let saga = put(
        &mut g,
        p,
        "Hidetsugu Consumes All // Vessel of the All-Consuming",
        Zone::Hand,
    );
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    for id in [large, land] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
    next_chapter(&mut g, saga);
    settle(&mut g);
    for id in [small, old] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    next_chapter(&mut g, saga);
    settle(&mut g);
    assert!(g.is_transformed(saga));
    assert_eq!(stats(&g, saga), (3, 3));
    assert!(g.keywords(saga).contains(Keywords::TRAMPLE));
}

#[test]
fn seshiro_can_counter_an_uncrewed_vehicle_and_transforms_into_a_hasty_five_five() {
    let p = Player::P0;
    let mut g = scenario(p);
    let vehicle = put(&mut g, p, "Prodigy's Prototype", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    let saga = put(
        &mut g,
        p,
        "Tales of Master Seshiro // Seshiro's Living Legacy",
        Zone::Hand,
    );
    cast(&mut g, saga, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(&mut g, target(foe));
    act(&mut g, target(vehicle));
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 1);
    assert!(g.keywords(vehicle).contains(Keywords::VIGILANCE));
    next_chapter(&mut g, saga);
    until(&mut g, target(vehicle));
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 2);
    next_chapter(&mut g, saga);
    settle(&mut g);
    assert!(g.is_transformed(saga));
    assert_eq!(stats(&g, saga), (5, 5));
    assert!(
        g.keywords(saga)
            .contains(Keywords::HASTE.union(Keywords::VIGILANCE))
    );
}

#[test]
fn kami_war_exiles_an_enemy_nonland_then_can_skip_the_bounce_and_still_force_discard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let enemy_land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let hand = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    let saga = put(
        &mut g,
        p,
        "The Kami War // O-Kagachi Made Manifest",
        Zone::Hand,
    );
    cast(&mut g, saga, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(&mut g, target(own));
    reject(&mut g, target(enemy_land));
    act(&mut g, target(enemy));
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    next_chapter(&mut g, saga);
    reject(&mut g, target(saga));
    until(&mut g, Action::FinishTargets);
    until(&mut g, Action::Discard { card: hand });
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Battlefield);
    assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
    next_chapter(&mut g, saga);
    settle(&mut g);
    assert!(g.is_transformed(saga));
    assert_eq!(g.object_view(saga).colors, 31);
}
