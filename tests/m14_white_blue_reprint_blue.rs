//! M14 blue reprints with live entry, spell, damage and untap interactions.
use crate::{
    flows::{advance, announce_activation, attack},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn next_turn(g: &mut Game) {
    g.state.step = Step::End;
    passes(g);
}

#[test]
fn archaeomancer_can_recover_its_own_reanimation_spell_or_an_instant() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let mage = put(&mut g, p, "Archaeomancer", Graveyard);
        let raise = put(&mut g, p, "Zombify", Hand);
        let instant = put(&mut g, p, "Cancel", Graveyard);
        let alien = put(&mut g, p.other(), "Shock", Graveyard);
        let body = put(&mut g, p, "Scroll Thief", Graveyard);
        cast(&mut g, raise, Some(Target::Card(mage)));
        passes(&mut g);
        assert_eq!(g.object_view(raise).zone, Graveyard);
        assert_eq!(stats(&g, mage), (1, 2));
        let select = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        reject(&mut g, select(alien));
        reject(&mut g, select(body));
        reject(&mut g, Action::FinishTargets);
        for (chosen, other) in [(instant, raise), (raise, instant)] {
            let mut child = g.clone();
            branch(&mut child, select(chosen));
            let mut stale = child.clone();
            stale.move_object(chosen, Exile);
            stale.move_object(chosen, Graveyard);
            settle(&mut stale);
            assert_eq!(stale.object_view(chosen).zone, Graveyard);
            settle(&mut child);
            assert_eq!(child.object_view(chosen).zone, Hand);
            assert_eq!(child.object_view(other).zone, Graveyard);
            assert!(child.on_battlefield(mage));
        }
    }
}

#[test]
fn scroll_thief_draws_once_per_player_hit_and_never_for_damage_to_a_blocker() {
    let mut g = scenario(P);
    let thief = put(&mut g, P, "Scroll Thief", Battlefield);
    let ajani = put(&mut g, P, "Ajani, Caller of the Pride", Battlefield);
    g.add_counter(ajani, CounterKind::Loyalty, 4);
    let guard = put(&mut g, Q, "Serra Angel", Battlefield);
    assert_eq!(stats(&g, thief), (1, 3));
    announce_activation(&mut g, ajani, 1);
    aim(&mut g, Target::Card(thief));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(
        g.keywords(thief)
            .contains(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    );
    attack(&mut g, thief);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    let mut blocked = g.clone();
    act(
        &mut blocked,
        Action::Block {
            attacker: thief,
            blocker: guard,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    advance(&mut blocked, |g| g.state.step == Step::Main2);
    assert_eq!(blocked.object_view(guard).damage, 2);
    assert_eq!(blocked.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(blocked.state.players[Q.index()].life, 20);
    act(&mut g, Action::FinishBlockers);
    for (step, hits) in [(Step::FirstStrikeDamage, 1), (Step::CombatDamage, 2)] {
        passes(&mut g);
        assert_eq!(g.state.step, step);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.players[Q.index()].life, 20 - hits);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            hits as u64
        );
        assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn cancel_counters_a_flashed_nephalia_seakite_but_cannot_counter_an_activation() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Soulmender", Battlefield);
    let cancel = put(&mut g, P, "Cancel", Hand);
    let bird = put(&mut g, Q, "Nephalia Seakite", Hand);
    let ground = put(&mut g, Q, "Bear Cub", Hand);
    announce_activation(&mut g, source, 0);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.actor(), Some(P));
    reject(&mut g, Action::AnnounceCast { card: cancel });
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(Q));
    reject(&mut g, Action::AnnounceCast { card: ground });
    g.state.players[Q.index()].mana = [0, 1, 0, 0, 0, 3];
    cast(&mut g, bird, None);
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    let mut landed = g.clone();
    settle(&mut landed);
    assert_eq!(stats(&landed, bird), (2, 3));
    assert!(
        landed
            .keywords(bird)
            .contains(Keywords::FLYING.union(Keywords::FLASH))
    );
    if g.actor() == Some(Q) {
        act(&mut g, Action::Pass);
    }
    g.state.players[P.index()].mana = [0, 2, 0, 0, 0, 1];
    cast(&mut g, cancel, Some(Target::Spell(bird)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.object_view(bird).zone, Graveyard);
    assert_eq!(g.object_view(cancel).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].life, 21);
}

#[test]
fn claustrophobia_taps_its_bearer_at_resolution_and_restricts_only_the_current_bearer() {
    let mut g = scenario(P);
    let old = put(&mut g, Q, "Bear Cub", Battlefield);
    let new = put(&mut g, Q, "Hill Giant", Battlefield);
    let aura = put(&mut g, P, "Claustrophobia", Hand);
    let shift = put(&mut g, P, "Aura Finesse", Hand);
    cast(&mut g, aura, Some(Target::Card(old)));
    passes(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(old)));
    assert!(!g.object_view(old).tapped);
    for early in [false, true] {
        let mut trial = g.clone();
        if !early {
            settle(&mut trial);
        }
        announce(&mut trial, shift, &[Target::Card(aura), Target::Card(new)]);
        settle(&mut trial);
        assert_eq!(trial.object_view(old).tapped, !early);
        assert_eq!(trial.object_view(new).tapped, early);
        assert_eq!(
            trial.object_view(aura).attached_to,
            Some(trial.object_ref(new))
        );
        for id in [old, new] {
            trial.state.objects[id as usize].tapped = true;
        }
        next_turn(&mut trial);
        assert_eq!(trial.state.active, Q);
        assert!(!trial.object_view(old).tapped);
        assert!(trial.object_view(new).tapped);
    }
}

#[test]
fn frost_breath_locks_the_already_tapped_target_but_not_a_new_incarnation() {
    let mut g = scenario(P);
    let tapped = put(&mut g, Q, "Bear Cub", Battlefield);
    let blink = put(&mut g, P, "Hill Giant", Battlefield);
    let old = g.object_ref(blink);
    g.state.objects[tapped as usize].tapped = true;
    let freeze = put(&mut g, P, "Frost Breath", Hand);
    let save = put(&mut g, P, "Cloudshift", Hand);
    announce(&mut g, freeze, &[Target::Card(tapped), Target::Card(blink)]);
    cast(&mut g, save, Some(Target::Card(blink)));
    settle(&mut g);
    assert_ne!(g.object_ref(blink), old);
    assert!(!g.object_view(blink).tapped);
    assert_eq!(
        g.observe(Q).next_controller_untap_locks,
        [g.object_ref(tapped)]
    );
    next_turn(&mut g);
    assert!(g.object_view(tapped).tapped);
    assert!(g.observe(P).next_controller_untap_locks.is_empty());
    next_turn(&mut g);
    next_turn(&mut g);
    assert!(!g.object_view(tapped).tapped);
}

#[test]
fn wall_of_frost_follows_the_attackers_controller_and_expires_even_if_untapped() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Battlefield);
    let wall = put(&mut g, Q, "Wall of Frost", Battlefield);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: wall,
        },
    );
    act(&mut g, Action::FinishBlockers);
    settle(&mut g);
    advance(&mut g, |g| g.state.step == Step::Main2);
    g.change_controller(g.object_ref(attacker), Q);
    assert_eq!(
        g.observe(Q).next_controller_untap_locks,
        [g.object_ref(attacker)]
    );
    let mut ready = g.clone();
    let untap = put(&mut ready, P, "Refocus", Hand);
    ready.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut ready, untap, Some(Target::Card(attacker)));
    settle(&mut ready);
    assert!(!ready.object_view(attacker).tapped);
    for (mut trial, still_tapped) in [(g, true), (ready, false)] {
        next_turn(&mut trial);
        assert_eq!(trial.state.active, Q);
        assert_eq!(trial.object_view(attacker).tapped, still_tapped);
        assert!(trial.observe(P).next_controller_untap_locks.is_empty());
        trial.state.objects[attacker as usize].tapped = true;
        next_turn(&mut trial);
        next_turn(&mut trial);
        assert!(!trial.object_view(attacker).tapped);
    }
}

#[test]
fn tome_scour_can_mill_a_short_library_of_its_controller_without_a_failed_draw() {
    let mut g = scenario(P);
    let library = g.state.players[P.index()].library.to_vec();
    for &card in &library[3..] {
        g.move_object(card, Exile);
    }
    let spell = put(&mut g, P, "Tome Scour", Hand);
    cast(&mut g, spell, Some(Target::Player(P)));
    settle(&mut g);
    assert!(g.state.players[P.index()].library.is_empty());
    assert_eq!(g.state.players[Q.index()].library.len(), 8);
    for &card in &library[..3] {
        assert_eq!(g.object_view(card).zone, Graveyard);
    }
    assert_eq!(g.object_view(spell).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    assert!(g.outcome().is_none());
}
