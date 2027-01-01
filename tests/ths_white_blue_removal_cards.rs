//! Attachments, exact departures, live target constraints and receipts from exile.
use crate::{
    flows::{cast_x, start_step},
    forks::{aim, branch},
    passes,
    support::*,
    ths_white_blue_devotion_cards::{scry_one, target},
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn chained_requires_a_mountain_you_control_and_returns_a_borrowed_creature_immediately() {
    let mut g = scenario(P);
    let mountain = put(&mut g, P, "Cinder Glade", Battlefield);
    let other = put(&mut g, Q, "Mountain", Battlefield);
    let land = put(&mut g, P, "Forest", Battlefield);
    let friend = put(&mut g, P, "Bear Cub", Battlefield);
    let captive = put(&mut g, P, "Hill Giant", Battlefield);
    g.change_controller(g.object_ref(captive), Q);
    let aura = put(&mut g, P, "Chained to the Rocks", Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: aura });
    for id in [land, other, friend] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(mountain));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    assert_eq!(
        g.object_view(aura).attached_to,
        Some(g.object_ref(mountain))
    );
    for id in [friend, mountain] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(captive));
    let mut early = g.clone();
    early.move_object(aura, Graveyard);
    settle(&mut early);
    assert!(early.on_battlefield(captive));
    assert_eq!(early.object_view(captive).controller, Q);
    let mut friendly = g.clone();
    friendly.change_controller(friendly.object_ref(captive), P);
    settle(&mut friendly);
    assert!(friendly.on_battlefield(captive));
    settle(&mut g);
    assert_eq!(g.object_view(captive).zone, Exile);
    g.change_controller(g.object_ref(mountain), Q);
    g.state_based_actions();
    assert_eq!(g.object_view(aura).zone, Graveyard);
    assert!(g.on_battlefield(captive));
    assert_eq!(g.object_view(captive).controller, P);
    assert!(g.state.stack.is_empty());
}

#[test]
fn chained_uses_current_control_of_the_land_and_an_exiled_token_never_returns() {
    let mut g = scenario(P);
    let mountain = put(&mut g, Q, "Mountain", Battlefield);
    g.change_controller(g.object_ref(mountain), P);
    g.create_tokens(Q, Card::from_name("@token/bng-centaur").unwrap(), 1, false);
    let token = g.controlled_token_ids(Q).next().unwrap();
    let aura = put(&mut g, P, "Chained to the Rocks", Hand);
    cast(&mut g, aura, Some(Target::Card(mountain)));
    let mut lost = g.clone();
    lost.change_controller(lost.object_ref(mountain), Q);
    settle(&mut lost);
    assert_eq!(lost.object_view(aura).zone, Graveyard);
    assert!(lost.on_battlefield(token));
    passes(&mut g);
    aim(&mut g, Target::Card(token));
    settle(&mut g);
    assert!(!g.on_battlefield(token));
    g.move_object(aura, Graveyard);
    g.state_based_actions();
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
}

#[test]
fn gift_returns_the_bearer_to_its_owner_then_reattaches_only_to_that_entry() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Battlefield);
    g.change_controller(g.object_ref(host), P);
    let aura = put(&mut g, P, "Gift of Immortality", Hand);
    let burn = put(&mut g, P, "Shock", Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 2];
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    let old = g.object_ref(host);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, burn, Some(Target::Card(host)));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    for id in [host, aura] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    assert_eq!(g.state.stack.len(), 1);
    let mut stolen = g.clone();
    stolen.move_object(host, Exile);
    stolen.move_object(host, Graveyard);
    settle(&mut stolen);
    start_step(&mut stolen, Step::End);
    settle(&mut stolen);
    for id in [host, aura] {
        assert_eq!(stolen.object_view(id).zone, Graveyard);
    }
    settle(&mut g);
    let returned = g.object_ref(host);
    assert_ne!(old, returned);
    assert_eq!(g.object_view(host).controller, Q);
    assert!(g.on_battlefield(host));
    assert_eq!(g.object_view(aura).zone, Graveyard);
    start_step(&mut g, Step::End);
    assert_eq!(g.state.stack.len(), 1);
    for id in [host, aura] {
        let mut blink = g.clone();
        blink.move_object(id, Exile);
        blink.move_object(id, if id == host { Battlefield } else { Graveyard });
        settle(&mut blink);
        assert_eq!(blink.object_view(aura).zone, Graveyard);
    }
    g.state.objects[host as usize].gained_keywords = Keywords::HEXPROOF;
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    let gift = g.object_view(aura);
    assert_eq!(gift.zone, Battlefield);
    assert_eq!(gift.controller, P);
    assert_eq!(gift.attached_to, Some(returned));
}

#[test]
fn glare_checks_live_white_including_multicolor_and_noncreatures_on_either_side() {
    for (owner, name) in [(P, "Glorious Anthem"), (Q, "Swiftblade Vindicator")] {
        let mut g = scenario(P);
        let permanent = put(&mut g, owner, name, Battlefield);
        let artifact = put(&mut g, Q, "Mind Stone", Battlefield);
        let blue = put(&mut g, Q, "Wind Drake", Battlefield);
        let land = put(&mut g, Q, "Plains", Battlefield);
        let glare = put(&mut g, P, "Glare of Heresy", Hand);
        g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
        act(&mut g, Action::AnnounceCast { card: glare });
        for id in [artifact, blue, land] {
            reject(&mut g, target(id));
        }
        aim(&mut g, Target::Card(permanent));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if g.is_creature(permanent) {
            let mut changed = g.clone();
            act(&mut changed, Action::Pass);
            let frog = put(&mut changed, Q, "Turn to Frog", Hand);
            cast(&mut changed, frog, Some(Target::Card(permanent)));
            settle(&mut changed);
            assert!(changed.on_battlefield(permanent));
            assert_eq!(changed.object_view(permanent).colors, colors::BLUE);
        }
        settle(&mut g);
        assert_eq!(g.object_view(permanent).zone, Exile);
    }
}

#[test]
fn vanquish_scries_after_attempted_destruction_but_skips_everything_on_power_loss() {
    let mut g = scenario(P);
    let small = put(&mut g, Q, "Hill Giant", Battlefield);
    let angel = put(&mut g, Q, "Serra Angel", Battlefield);
    let god = put(&mut g, Q, "Heliod, God of the Sun", Battlefield);
    put(&mut g, Q, "Serra Angel", Battlefield);
    assert_eq!(stats(&g, god), (5, 6));
    let removal = put(&mut g, P, "Vanquish the Foul", Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 5];
    act(&mut g, Action::AnnounceCast { card: removal });
    reject(&mut g, target(small));
    for id in [angel, god] {
        let mut trial = g.clone();
        aim(&mut trial, Target::Card(id));
        pay(&mut trial);
        assert_eq!(trial.state.players[0].mana, [0; 6]);
        if id == angel {
            let mut shrunk = trial.clone();
            let frog = put(&mut shrunk, Q, "Turn to Frog", Hand);
            act(&mut shrunk, Action::Pass);
            cast(&mut shrunk, frog, Some(Target::Card(angel)));
            settle(&mut shrunk);
            assert_eq!(stats(&shrunk, angel), (1, 1));
            assert!(shrunk.on_battlefield(angel));
        }
        passes(&mut trial);
        assert_eq!(
            trial.object_view(id).zone,
            if id == god { Battlefield } else { Graveyard }
        );
        scry_one(&mut trial, P);
        settle(&mut trial);
    }
}

#[test]
fn curse_demands_exactly_x_and_uses_each_actual_exiles_last_controller() {
    let mut g = scenario(P);
    let stolen = put(&mut g, Q, "Bear Cub", Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    let stale = put(&mut g, Q, "Bear Cub", Battlefield);
    let spare = put(&mut g, P, "Hill Giant", Battlefield);
    g.create_tokens(P, Card::from_name("@token/bng-centaur").unwrap(), 1, false);
    let token = g.controlled_token_ids(P).next().unwrap();
    let spell = put(&mut g, P, "Curse of the Swine", Hand);
    let mut zero = g.clone();
    zero.state.players[0].mana = [0, 2, 0, 0, 0, 0];
    cast_x(&mut zero, spell, 0, &[]);
    settle(&mut zero);
    assert_eq!(zero.state.players[0].mana, [0; 6]);
    assert_eq!(zero.controlled_token_ids(P).collect::<Vec<_>>(), [token]);
    assert_eq!(zero.controlled_token_ids(Q).count(), 0);

    g.state.players[0].mana = [0, 2, 0, 0, 0, 4];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::ChooseX { value: 5 });
    branch(&mut g, Action::ChooseX { value: 4 });
    for id in [stolen, token, other, stale] {
        reject(&mut g, Action::FinishTargets);
        act(&mut g, target(id));
        reject(&mut g, target(id));
    }
    reject(&mut g, target(spare));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.move_object(stale, Exile);
    g.move_object(stale, Battlefield);
    settle(&mut g);
    assert!(g.on_battlefield(stale) && g.on_battlefield(spare));
    assert!(!g.on_battlefield(token));
    for id in [stolen, other] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    for (p, count) in [(P, 2), (Q, 1)] {
        assert_eq!(g.controlled_token_ids(p).count(), count);
        for id in g.controlled_token_ids(p) {
            let t = g.object_view(id);
            assert!(t.has_subtype("Boar") && !t.tapped);
            assert_eq!(
                (t.power, t.toughness, t.colors, t.kinds),
                (2, 2, colors::GREEN, CREATURE_KIND)
            );
        }
    }
}

#[test]
fn sea_gods_revenge_returns_to_owners_and_scries_with_no_targets_or_a_survivor() {
    for count in 0..=3 {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Bear Cub", Battlefield);
        let stolen = put(&mut g, P, "Hill Giant", Battlefield);
        g.change_controller(g.object_ref(stolen), Q);
        let [a, b, extra] = [(); 3].map(|_| put(&mut g, Q, "Bear Cub", Battlefield));
        let ids = [stolen, a, b];
        let card = put(&mut g, P, "Sea God's Revenge", Hand);
        g.state.players[0].mana = [0, 1, 0, 0, 0, 5];
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(own));
        for &id in &ids[..count] {
            act(&mut g, target(id));
            reject(&mut g, target(id));
        }
        if count == 3 {
            reject(&mut g, target(extra));
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if count != 0 {
            let mut friendly = g.clone();
            for &id in &ids[..count] {
                friendly.change_controller(friendly.object_ref(id), P);
            }
            settle(&mut friendly);
            assert!(ids.iter().all(|&id| friendly.on_battlefield(id)));
        }
        if count == 3 {
            g.move_object(a, Exile);
            g.move_object(a, Battlefield);
        }
        passes(&mut g);
        for (i, id) in ids.into_iter().enumerate() {
            let bounced = i < count && !(count == 3 && id == a);
            assert_eq!(
                g.object_view(id).zone,
                if bounced { Hand } else { Battlefield }
            );
            if bounced {
                assert_eq!(
                    g.object_view(id).controller,
                    if id == stolen { P } else { Q }
                );
            }
        }
        scry_one(&mut g, P);
        settle(&mut g);
    }
}
