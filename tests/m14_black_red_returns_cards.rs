//! Exact graveyard arrivals, sacrifices and regeneration.
use crate::{
    activation,
    flows::{advance, attack},
    forks::{aim, branch},
    passes, pay_with,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn grim_return_requires_this_turn_and_this_graveyard_arrival_and_can_steal_the_victim() {
    let mut g = scenario(Q);
    let last = put(&mut g, Q, "Bear Cub", Battlefield);
    g.move_object(last, Graveyard);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == P && g.state.step == Step::Main1
    });
    for player in &mut g.state.players {
        player.mana = [8; 6];
    }
    let countered = put(&mut g, P, "Hill Giant", Hand);
    cast(&mut g, countered, None);
    act(&mut g, Action::Pass);
    let cancel = put(&mut g, Q, "Cancel", Hand);
    cast(&mut g, cancel, Some(Target::Spell(countered)));
    settle(&mut g);
    assert_eq!(g.object_view(countered).zone, Graveyard);

    let discarded = put(&mut g, Q, "Bear Cub", Hand);
    g.move_object(discarded, Graveyard);
    let artifact = put(&mut g, P, "Mind Stone", Battlefield);
    g.move_object(artifact, Graveyard);
    let stale = put(&mut g, P, "Bear Cub", Battlefield);
    g.move_object(stale, Graveyard);
    g.move_object(stale, Exile);
    g.move_object(stale, Graveyard);
    let own = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    let sweep = put(&mut g, P, "Day of Judgment", Hand);
    cast(&mut g, sweep, None);
    settle(&mut g);
    let arrival = g.object_ref(enemy);
    let spell = put(&mut g, P, "Grim Return", Hand);
    let rebirth = put(&mut g, Q, "Vile Rebirth", Hand);
    let mut race = g.clone();
    act(&mut race, Action::Pass);
    cast(&mut race, rebirth, Some(Target::Card(enemy)));
    act(&mut race, Action::Pass);
    cast(&mut race, spell, Some(Target::Card(enemy)));
    settle(&mut race);
    assert_eq!(race.object_view(enemy).controller, P);
    assert_eq!(race.controlled_token_ids(Q).count(), 0);

    act(&mut g, Action::AnnounceCast { card: spell });
    for id in [last, countered, discarded, artifact, stale] {
        reject(&mut g, target_card(id));
    }
    assert!(g.legal_actions().contains(&target_card(own)));
    branch(&mut g, target_card(enemy));
    pay(&mut g);
    let mut gone = g.clone();
    act(&mut gone, Action::Pass);
    cast(&mut gone, rebirth, Some(Target::Card(enemy)));
    settle(&mut gone);
    assert_eq!(gone.object_view(enemy).zone, Exile);
    assert_eq!(gone.controlled_token_ids(Q).count(), 1);
    let mut new_death = g.clone();
    new_death.move_object(enemy, Battlefield);
    new_death.move_object(enemy, Graveyard);
    settle(&mut new_death);
    assert_eq!(new_death.object_view(enemy).zone, Graveyard);

    settle(&mut g);
    let view = g.object_view(enemy);
    assert_eq!(
        (view.zone, view.controller, view.owner),
        (Battlefield, P, Q)
    );
    assert!(!view.tapped);
    assert_ne!(g.object_ref(enemy), arrival);
}

#[test]
fn the_thief_pays_for_tenacious_dead_but_the_owner_gets_it_back_tapped() {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Tenacious Dead", Battlefield);
    let steal = put(&mut g, P, "Act of Treason", Hand);
    cast(&mut g, steal, Some(Target::Card(body)));
    settle(&mut g);
    let barrage = put(&mut g, P, "Barrage of Expendables", Battlefield);
    act(&mut g, activation(barrage, 0));
    aim(&mut g, Target::Player(Q));
    pay_with(&mut g, body);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.object_view(body).zone, Graveyard);
    let arrival = g.object_ref(body);
    let mut stale = g.clone();
    act(&mut stale, Action::Pass);
    let exile = put(&mut stale, Q, "Vile Rebirth", Hand);
    cast(&mut stale, exile, Some(Target::Card(body)));
    passes(&mut stale);
    assert_eq!(stale.object_view(body).zone, Exile);
    passes(&mut stale);
    let payment = Action::PayResolutionMana {
        payment: [0, 0, 1, 0, 0, 1],
    };
    branch(&mut stale, payment.clone());
    settle(&mut stale);
    assert_eq!(stale.object_view(body).zone, Exile);
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::ResolutionMana { player: P });
    assert!(g.observe(Q).actions.is_empty());
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    let mut declined = g.clone();
    branch(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.object_view(body).zone, Graveyard);
    let mana = g.state.players[0].mana;
    branch(&mut g, payment);
    assert_eq!(g.state.players[0].mana[2], mana[2] - 1);
    assert_eq!(g.state.players[0].mana[5], mana[5] - 1);
    let view = g.object_view(body);
    assert_eq!(
        (view.zone, view.controller, view.tapped),
        (Battlefield, Q, true)
    );
    assert_ne!(g.object_ref(body), arrival);
    assert_eq!(g.state.players[1].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
}

#[test]
fn barrage_deals_the_damage_itself_and_can_sacrifice_its_own_target() {
    let mut g = scenario(P);
    let barrage = put(&mut g, P, "Barrage of Expendables", Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    reject(&mut g, activation(barrage, 0));
    let body = put(&mut g, P, "Child of Night", Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, activation(barrage, 0));
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    branch(&mut g, activation(barrage, 0));
    for target in [Target::Card(body), Target::Card(enemy), Target::Player(Q)] {
        let mut child = g.clone();
        aim(&mut child, target);
        let object = child.object_ref(enemy);
        reject(&mut child, Action::ChooseAdditionalCost { object });
        pay_with(&mut child, body);
        assert_eq!(child.object_view(body).zone, Graveyard);
        assert_eq!(child.state.players[0].mana, [0; 6]);
        assert_eq!(
            child.state.stack[0].source.unwrap().object,
            child.object_ref(barrage)
        );
        settle(&mut child);
        assert_eq!(child.state.players[0].life, 20);
        assert_eq!(
            child.state.players[1].life,
            if target == Target::Player(Q) { 19 } else { 20 }
        );
        assert_eq!(
            child.object_view(enemy).damage,
            if target == Target::Card(enemy) { 1 } else { 0 }
        );
    }
}

#[test]
fn warlord_sacrifices_another_creature_and_regenerates_against_exactly_one_destruction() {
    let mut g = scenario(P);
    let warlord = put(&mut g, P, "Vampire Warlord", Battlefield);
    let rival = put(&mut g, Q, "Bear Cub", Battlefield);
    g.state.players[0].mana = [0; 6];
    reject(&mut g, activation(warlord, 0));
    let cost = put(&mut g, P, "Bear Cub", Battlefield);
    act(&mut g, activation(warlord, 0));
    for id in [warlord, rival] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay_with(&mut g, cost);
    assert_eq!(g.object_view(cost).zone, Graveyard);
    assert!(g.observe(P).regeneration_shields.is_empty());
    settle(&mut g);
    assert_eq!(g.observe(P).regeneration_shields.len(), 1);
    assert!(!g.object_view(warlord).tapped);
    g.state.players[0].mana = [8; 6];
    for (name, destination) in [("Last Gasp", Graveyard), ("Liturgy of Blood", Battlefield)] {
        let mut child = g.clone();
        let spell = put(&mut child, P, name, Hand);
        cast(&mut child, spell, Some(Target::Card(warlord)));
        settle(&mut child);
        assert_eq!(child.object_view(warlord).zone, destination);
        if destination == Battlefield {
            assert!(child.object_view(warlord).tapped);
        }
    }
    attack(&mut g, warlord);
    assert!(g.object_view(warlord).attacking);
    g.state.players[0].mana = [8; 6];
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(warlord)));
    settle(&mut g);
    let view = g.object_view(warlord);
    assert!(view.tapped && !view.attacking);
    assert_eq!(view.damage, 0);
    assert!(g.observe(P).regeneration_shields.is_empty());
    let kill = put(&mut g, P, "Murder", Hand);
    cast(&mut g, kill, Some(Target::Card(warlord)));
    settle(&mut g);
    assert_eq!(g.object_view(warlord).zone, Graveyard);
}
