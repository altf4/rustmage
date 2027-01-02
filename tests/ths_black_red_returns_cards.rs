//! Interactions between Whip's replacement and Rescue's two distinct return links.
use crate::{
    flows::start_step,
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn whip_back(g: &mut Game, whip: CardId, target: CardId) {
    branch(g, activate(whip));
    aim(g, Target::Card(target));
    let payment = [0, 0, 2, 0, 0, 2];
    branch(g, Action::PayCosts { payment });
    assert!(g.object_view(whip).tapped);
}

fn rescue(g: &mut Game, spell: CardId, target: CardId, cost: CardId) {
    act(g, Action::AnnounceCast { card: spell });
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(cost),
        },
    );
    aim(g, Target::Card(target));
    assert_eq!(g.state.pending, Pending::AdditionalCost { player: P });
    let bad = g.object_ref(target);
    reject(g, Action::ChooseAdditionalCost { object: bad });
    let object = g.object_ref(cost);
    branch(g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        branch(
            g,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 4],
            },
        );
    }
}

#[test]
fn whip_restricts_timing_and_graveyard_then_exiles_the_exact_entrant() {
    let mut g = scenario(P);
    let whip = put(&mut g, P, "Whip of Erebos", Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    assert!(g.keywords(ally).contains(Keywords::LIFELINK));
    assert!(!g.keywords(enemy).contains(Keywords::LIFELINK));
    put(&mut g, Q, "Hill Giant", Graveyard);
    put(&mut g, P, "Shock", Graveyard);
    reject(&mut g, activate(whip));
    let target = put(&mut g, P, "Hill Giant", Graveyard);
    let mut response = g.clone();
    let spell = put(&mut response, P, "Shock", Hand);
    cast(&mut response, spell, Some(Target::Player(Q)));
    reject(&mut response, activate(whip));
    whip_back(&mut g, whip, target);

    let mut stale = g.clone();
    stale.move_object(target, Exile);
    stale.move_object(target, Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(target).zone, Graveyard);
    assert!(stale.state.delayed_returns.is_none());

    settle(&mut g);
    assert!(g.on_battlefield(target));
    assert!(
        g.keywords(target)
            .contains(Keywords::HASTE.union(Keywords::LIFELINK))
    );
    g.move_object(whip, Graveyard);
    assert!(!g.keywords(target).contains(Keywords::LIFELINK));
    assert!(g.keywords(target).contains(Keywords::HASTE));
    let mut bounced = g.clone();
    let bounce = put(&mut bounced, P, "Unsummon", Hand);
    cast(&mut bounced, bounce, Some(Target::Card(target)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(target).zone, Exile);
    let mut blinked = g.clone();
    let blink = put(&mut blinked, P, "Splash Portal", Hand);
    cast(&mut blinked, blink, Some(Target::Card(target)));
    settle(&mut blinked);
    assert_ne!(blinked.object_ref(target), g.object_ref(target));
    start_step(&mut blinked, Step::End);
    settle(&mut blinked);
    assert!(blinked.on_battlefield(target));
    assert!(!blinked.keywords(target).contains(Keywords::HASTE));

    start_step(&mut g, Step::End);
    assert_eq!(g.state.stack.len(), 1);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(target).zone, Exile);
}

#[test]
fn rescue_sacrifices_now_and_returns_both_under_the_casters_control_next_upkeep() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Rescue from the Underworld", Hand);
    let target = put(&mut g, P, "Impassioned Orator", Graveyard);
    let stolen = put(&mut g, Q, "Impassioned Orator", Battlefield);
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.record_control(g.object_ref(stolen), P, None);
    rescue(&mut g, spell, target, stolen);
    assert_eq!(g.object_view(stolen).zone, Graveyard);

    let mut stale = g.clone();
    stale.move_object(target, Exile);
    stale.move_object(target, Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Graveyard);
    start_step(&mut stale, Step::Upkeep);
    assert!(stale.state.stack.is_empty());
    assert_eq!(stale.object_view(stolen).zone, Graveyard);

    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Exile);
    g.state.active = Q;
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.state.active = P;
    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].targets.is_empty());
    passes(&mut g);
    for _ in 0..2 {
        if !matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
            break;
        }
        choose(&mut g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
    crate::flows::resolve(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert_eq!(g.object_view(stolen).owner, Q);
    for id in [stolen, target] {
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).controller, P);
    }
}

#[test]
fn rescue_tracks_whips_exiled_sacrifice_independently_of_the_graveyard_target() {
    let mut g = scenario(P);
    let whip = put(&mut g, P, "Whip of Erebos", Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Graveyard);
    whip_back(&mut g, whip, giant);
    settle(&mut g);
    let target = put(&mut g, P, "Bear Cub", Graveyard);
    let spell = put(&mut g, P, "Rescue from the Underworld", Hand);
    rescue(&mut g, spell, target, giant);
    assert_eq!(g.object_view(giant).zone, Exile);
    settle(&mut g);
    start_step(&mut g, Step::End);
    settle(&mut g);
    start_step(&mut g, Step::Upkeep);
    for (stale, other, zone, via) in [
        (target, giant, Graveyard, Exile),
        (giant, target, Exile, Graveyard),
    ] {
        let mut child = g.clone();
        child.move_object(stale, via);
        child.move_object(stale, zone);
        settle(&mut child);
        assert_eq!(child.object_view(stale).zone, zone);
        assert!(child.on_battlefield(other));
        assert!(!child.object_view(other).exile_on_exit);
        assert!(!child.keywords(other).contains(Keywords::HASTE));
    }
}
