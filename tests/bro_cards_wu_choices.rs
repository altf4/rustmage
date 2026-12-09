//! Entry choices, restrictions, recovery, and graveyard-dependent white and blue spells.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
fn pass(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn cast_name(g: &mut Game, p: Player, name: &str, t: Option<CardId>) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, t.map(Target::Card));
    id
}
fn target(g: &mut Game, id: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}
fn end_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn activation(id: CardId, a: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: a,
        counter_payment: Counters::default(),
    }
}
fn start(g: &mut Game, id: CardId, a: u16, t: Option<CardId>) {
    act(g, activation(id, a));
    if let Some(t) = t {
        target(g, t);
    }
    end_targets(g);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn drain(g: &mut Game) {
    for _ in 0..64 {
        if g.state.pending == Pending::Priority {
            if g.state.stack.is_empty() && g.state.resolving.is_none() {
                return;
            }
            act(g, Action::Pass);
        } else if let Some(a) = g.legal_actions().into_iter().find(|a| {
            matches!(
                a,
                Action::PutTrigger { .. }
                    | Action::FinishTargets
                    | Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
            )
        }) {
            act(g, a);
        } else {
            panic!("choice {:?}", g.state.pending);
        }
    }
    panic!("resolution failed to finish");
}
fn token_count(g: &Game, id: usize) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.is_token()
                && o.card == Card::from_catalogue_id(id as u16)
        })
        .count()
}
#[test]
fn airlift_and_fallaji_recover_only_eligible_cards_from_their_own_mill() {
    let p = Player::P1;
    for (name, wanted, rejected) in [
        ("Airlift Chaplain", "Plains", "Shock"),
        ("Fallaji Archaeologist", "Shock", "Plains"),
    ] {
        let mut g = scenario(p);
        let stale = put(&mut g, p, wanted, Zone::Graveyard);
        let yes = put(&mut g, p, wanted, Zone::Library);
        let no = put(&mut g, p, rejected, Zone::Library);
        put(&mut g, p, "Hill Giant", Zone::Library);
        let source = cast_name(&mut g, p, name, None);
        pass(&mut g);
        pass(&mut g);
        let recover = |g: &Game, id| Action::RecoverMilled {
            object: Some(g.object_ref(id)),
        };
        assert!(!g.legal_actions().contains(&recover(&g, stale)));
        assert!(!g.legal_actions().contains(&recover(&g, no)));
        let mut decline = g.clone();
        act(&mut decline, Action::RecoverMilled { object: None });
        assert_eq!(decline.counter_count(source, CounterKind::PlusOne), 1);
        let take = recover(&g, yes);
        act(&mut g, take);
        assert_eq!(g.object_view(yes).zone, Zone::Hand);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    }
}
#[test]
fn wake_exiles_both_graves_itself_and_closes_noncreature_casts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Shock", Zone::Graveyard);
    let b = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let wake = cast_name(&mut g, p, "Calamity's Wake", None);
    settle(&mut g);
    for id in [a, b, wake] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.finish_cleanup();
    assert!(!g.observe(p).noncreature_casting_prohibited);
    g.state.active = p;
    g.state.priority = p;
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana[3] = 1;
    cast(&mut g, spell, Some(Target::Player(p.other())));
}
#[test]
fn plains_count_limits_exile_and_recommission_checks_entering_type() {
    let p = Player::P0;
    let mut g = scenario(p);
    let foe = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, p, "Plains", Zone::Battlefield);
    let second = put(&mut g, p, "Plains", Zone::Battlefield);
    cast_name(&mut g, p, "Lay Down Arms", Some(foe));
    let mut miss = g.clone();
    miss.move_object(first, Zone::Hand);
    settle(&mut miss);
    assert_eq!(miss.object_view(foe).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Exile);
    assert_eq!(g.state.players[p.other().index()].life, 23);
    assert_eq!(g.object_view(second).zone, Zone::Battlefield);
    for (name, counters) in [("Grizzly Bears", 1), ("Short Bow", 0)] {
        let t = put(&mut g, p, name, Zone::Graveyard);
        cast_name(&mut g, p, "Recommission", Some(t));
        settle(&mut g);
        assert_eq!(g.object_view(t).zone, Zone::Battlefield);
        assert_eq!(g.counter_count(t, CounterKind::PlusOne), counters);
    }
}
#[test]
fn the_two_lorans_target_different_zones_and_draw_for_both_players() {
    let p = Player::P1;
    let mut g = scenario(p);
    let artifact = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let loran = cast_name(&mut g, p, "Loran of the Third Path", None);
    pass(&mut g);
    target(&mut g, artifact);
    drain(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    g.state.objects[loran as usize].summoning_sick = false;
    act(&mut g, activation(loran, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    end_targets(&mut g);
    pay(&mut g);
    drain(&mut g);
    for s in &g.state.players {
        assert_eq!(s.cards_drawn_this_turn, 1);
    }
    let relic = put(&mut g, p, "Short Bow", Zone::Graveyard);
    cast_name(&mut g, p, "Loran, Disciple of History", None);
    pass(&mut g);
    target(&mut g, relic);
    drain(&mut g);
    assert_eq!(g.object_view(relic).zone, Zone::Hand);
}
#[test]
fn excavation_rescues_an_unearthed_onulet_before_its_replacement_and_gains_life() {
    let p = Player::P0;
    let mut g = scenario(p);
    let e = put(&mut g, p, "Meticulous Excavation", Zone::Battlefield);
    let creature = put(&mut g, p, "Tocasia's Onulet", Zone::Graveyard);
    start(&mut g, creature, 0, None);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
    assert!(g.keywords(creature).contains(Keywords::HASTE));
    start(&mut g, e, 0, Some(creature));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].life, 22);
}
#[test]
fn repair_recovers_artifact_and_partition_gives_owner_permission() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Short Bow", Zone::Graveyard);
    cast_name(&mut g, p, "Repair and Recharge", Some(gear));
    settle(&mut g);
    assert_eq!(g.object_view(gear).zone, Zone::Battlefield);
    assert_eq!(token_count(&g, 6972), 1);
    cast_name(&mut g, p, "Soul Partition", Some(gear));
    settle(&mut g);
    assert_eq!(g.object_view(gear).zone, Zone::Exile);
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceExile { card: gear })
    );
}
#[test]
fn sieges_counter_and_soldier_replacement_and_welcome_respect_batch_size() {
    let p = Player::P0;
    let mut g = scenario(p);
    let veteran = put(&mut g, p, "Siege Veteran", Zone::Battlefield);
    let ally = put(&mut g, p, "Yotian Medic", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    target(&mut g, ally);
    drain(&mut g);
    assert_eq!(g.counter_count(ally, CounterKind::PlusOne), 1);
    put(&mut g, p, "Tocasia's Welcome", Zone::Battlefield);
    g.move_object(ally, Zone::Graveyard);
    g.prepare_triggers();
    drain(&mut g);
    assert_eq!(token_count(&g, 6973), 1);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    g.move_object(veteran, Zone::Graveyard);
    g.prepare_triggers();
    drain(&mut g);
    assert_eq!(token_count(&g, 6973), 1);
}
#[test]
fn survivors_mill_cost_and_unions_draw_precede_the_life_count() {
    let p = Player::P1;
    let mut g = scenario(p);
    let survivor = put(&mut g, p, "Survivor of Korlis", Zone::Graveyard);
    start(&mut g, survivor, 0, None);
    assert_eq!(g.object_view(survivor).zone, Zone::Exile);
    pass(&mut g);
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 2);
    assert!(g.observe(p.other()).library_choice.is_none());
    drain(&mut g);
    put(&mut g, p, "Shock", Zone::Hand);
    cast_name(&mut g, p, "Union of the Third Path", None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
}
