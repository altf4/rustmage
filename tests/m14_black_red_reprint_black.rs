//! Timing, costs and turn history for the black reprints.
use crate::{
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn altars_reap_sacrifices_the_newt_before_drawing() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Altar's Reap", Hand);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 1];
    let start = Action::AnnounceCast { card: spell };
    reject(&mut g, start.clone());
    let newt = put(&mut g, P, "Festering Newt", Battlefield);
    let other = put(&mut g, P, "Hill Giant", Battlefield);
    branch(&mut g, start);
    let payment = |id| Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    };
    let (illegal, legal) = (payment(enemy), payment(newt));
    reject(&mut g, illegal);
    branch(&mut g, legal);
    pay(&mut g);
    assert_eq!(g.object_view(newt).zone, Graveyard);
    assert!(g.on_battlefield(other));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.observe(Q).actions.is_empty());
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut g, target(other));
    branch(&mut g, target(enemy));
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(stats(&g, enemy), (2, 2));
    passes(&mut g);
    assert_eq!(stats(&g, enemy), (1, 1));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    passes(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(g.hand_count(P), 2);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, enemy), (2, 2));
}

#[test]
fn corrupt_counts_the_remaining_nonbasic_swamp_at_resolution() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Swamp", Battlefield);
    put(&mut g, P, "Watery Grave", Battlefield);
    put(&mut g, P, "Mountain", Battlefield);
    put(&mut g, Q, "Blood Crypt", Battlefield);
    let spell = put(&mut g, P, "Corrupt", Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    let mut unchanged = g.clone();
    settle(&mut unchanged);
    assert_eq!(
        (
            unchanged.state.players[0].life,
            unchanged.state.players[1].life
        ),
        (22, 18)
    );
    act(&mut g, Action::Pass);
    let response = put(&mut g, Q, "Boomerang", Hand);
    cast(&mut g, response, Some(Target::Card(land)));
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Hand);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (21, 19));
}

#[test]
fn liturgy_adds_mana_after_regeneration_but_not_for_an_absent_target() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Hill Giant", Battlefield);
    let spell = put(&mut g, P, "Liturgy of Blood", Hand);
    g.state.players[0].mana = [0, 0, 2, 0, 0, 3];
    cast(&mut g, spell, Some(Target::Card(victim)));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    act(&mut g, Action::Pass);
    let mut gone = g.clone();
    let bounce = put(&mut gone, Q, "Unsummon", Hand);
    cast(&mut gone, bounce, Some(Target::Card(victim)));
    settle(&mut gone);
    assert_eq!(gone.object_view(victim).zone, Hand);
    assert_eq!(gone.state.players[0].mana, [0; 6]);
    let shield = put(&mut g, Q, "Necrobite", Hand);
    cast(&mut g, shield, Some(Target::Card(victim)));
    passes(&mut g);
    assert_eq!(g.observe(P).regeneration_shields.len(), 1);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    assert!(g.on_battlefield(victim) && g.object_view(victim).tapped);
    assert!(g.observe(P).regeneration_shields.is_empty());
    assert_eq!(g.state.players[0].mana, [0, 0, 3, 0, 0, 0]);
}

#[test]
fn nightwing_shade_requires_black_for_each_temporary_pump() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Nightwing Shade", Hand);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 4];
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(stats(&g, card), (2, 2));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    let pump = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, pump.clone());
    for n in [3, 4] {
        g.state.players[0].mana = [0, 0, 1, 0, 0, 1];
        branch(&mut g, pump.clone());
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(stats(&g, card), (n, n));
    }
    reject(&mut g, pump);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, card), (2, 2));
    assert!(g.keywords(card).contains(Keywords::FLYING));
}

#[test]
fn sengir_vampire_remembers_nonlethal_combat_damage_only_this_turn() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Sengir Vampire", Battlefield);
    let blocker = put(&mut g, Q, "Mammoth Spider", Battlefield);
    let kill = put(&mut g, P, "Doom Blade", Hand);
    let lands = [
        put(&mut g, P, "Swamp", Battlefield),
        put(&mut g, P, "Swamp", Battlefield),
    ];
    assert!(g.keywords(attacker).contains(Keywords::FLYING));
    attack(&mut g, attacker);
    advance(&mut g, |s| s.state.pending == Pending::Blockers);
    branch(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |s| s.state.step == Step::Main2);
    assert_eq!(g.object_view(blocker).damage, 4);
    assert_eq!(g.object_view(attacker).counters.plus_one, 0);
    for same_turn in [true, false] {
        let mut line = g.clone();
        if !same_turn {
            advance(&mut line, |s| {
                s.state.step == Step::Upkeep && s.state.active == Q
            });
            assert_eq!(line.object_view(blocker).damage, 0);
            act(&mut line, Action::Pass);
        }
        for card in lands {
            act(&mut line, Action::TapMana { card });
        }
        cast(&mut line, kill, Some(Target::Card(blocker)));
        passes(&mut line);
        assert_eq!(line.object_view(blocker).zone, Graveyard);
        assert_eq!(line.state.stack.len(), usize::from(same_turn));
        settle(&mut line);
        assert_eq!(
            line.object_view(attacker).counters.plus_one,
            if same_turn { 1 } else { 0 }
        );
    }
}

#[test]
fn only_the_first_vile_rebirth_to_exile_a_creature_creates_a_zombie() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let body = put(&mut g, owner, "Hill Giant", Graveyard);
        let first = put(&mut g, P, "Vile Rebirth", Hand);
        cast(&mut g, first, Some(Target::Card(body)));
        act(&mut g, Action::Pass);
        let response = put(&mut g, Q, "Vile Rebirth", Hand);
        cast(&mut g, response, Some(Target::Card(body)));
        passes(&mut g);
        assert_eq!(g.object_view(body).zone, Exile);
        let zombies: Vec<_> = g.controlled_token_ids(Q).collect();
        assert_eq!(zombies.len(), 1);
        let token = zombies[0];
        assert!(g.has_subtype(token, "Zombie") && !g.object_view(token).tapped);
        assert_eq!(g.object_view(token).colors, colors::BLACK);
        assert_eq!(stats(&g, token), (2, 2));
        passes(&mut g);
        assert_eq!(g.object_view(first).zone, Graveyard);
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        assert_eq!(g.controlled_token_ids(Q).collect::<Vec<_>>(), zombies);
    }
}
