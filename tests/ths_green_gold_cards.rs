//! Monstrosity, activation costs and the granted combat abilities.
use crate::{
    flows::{advance, cast_x},
    forks::{aim, branch},
    passes,
    support::*,
};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[track_caller]
pub(super) fn activate(g: &mut Game, card: CardId, index: u16, targets: &[CardId]) {
    act(g, ability(card, index));
    for &id in targets {
        act(g, target(id));
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

pub(super) fn attackers(g: &mut Game, ids: &[CardId]) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in ids {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

pub(super) fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}

pub(super) fn end(g: &mut Game) {
    g.state.step = Step::End;
    passes(g);
}

#[test]
fn fixed_monstrosity_uses_each_printed_price_only_the_first_resolution_grows() {
    for (name, cost, base, growth, before, after) in [
        (
            "Nessian Asp",
            [0, 0, 0, 0, 1, 6],
            (4, 5),
            4,
            Keywords::REACH,
            Keywords::NONE,
        ),
        (
            "Fleecemane Lion",
            [1, 0, 0, 0, 1, 3],
            (3, 3),
            1,
            Keywords::NONE,
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        ),
        (
            "Colossus of Akros",
            [0, 0, 0, 0, 0, 10],
            (10, 10),
            10,
            Keywords::DEFENDER.union(Keywords::INDESTRUCTIBLE),
            Keywords::TRAMPLE,
        ),
        (
            "Polis Crusher",
            [0, 0, 0, 1, 1, 4],
            (4, 4),
            3,
            Keywords::TRAMPLE,
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Battlefield);
        assert_eq!(stats(&g, unit), base);
        assert!(!g.object_view(unit).monstrous);
        assert!(g.keywords(unit).contains(before));
        if after != Keywords::NONE {
            assert!(!g.keywords(unit).contains(after));
        }
        if name == "Colossus of Akros" {
            let mut blocked = g.clone();
            advance(&mut blocked, |g| g.state.pending == Pending::Attackers);
            reject(&mut blocked, Action::Attack { card: unit });
        }
        g.state.players[P.index()].mana = cost;
        g.state.players[P.index()].mana[5] -= 1;
        reject(&mut g, ability(unit, 0));
        for _ in 0..2 {
            g.state.players[P.index()].mana = cost;
            activate(&mut g, unit, 0, &[]);
            assert_eq!(g.state.players[P.index()].mana, [0; 6]);
            settle(&mut g);
            assert!(g.object_view(unit).monstrous);
            assert_eq!(g.counter_count(unit, CounterKind::PlusOne), growth);
            assert_eq!(
                stats(&g, unit),
                (base.0 + i128::from(growth), base.1 + i128::from(growth))
            );
            assert!(g.keywords(unit).contains(before.union(after)));
        }
        if name == "Colossus of Akros" {
            attackers(&mut g, &[unit]);
            assert!(g.object_view(unit).tapped);
        }
        if name == "Fleecemane Lion" {
            g.set_counters(unit, Counters::default());
            assert_eq!(stats(&g, unit), (3, 3));
            assert!(g.keywords(unit).contains(after));
            let other = put(&mut g, Q, "Bear Cub", Battlefield);
            let spell = put(&mut g, Q, "Murder", Hand);
            act(&mut g, Action::Pass);
            act(&mut g, Action::AnnounceCast { card: spell });
            reject(&mut g, target(unit));
            aim(&mut g, Target::Card(other));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(other).zone, Graveyard);
            assert!(g.object_view(unit).monstrous);
        }
    }
}

#[test]
fn arbor_colossus_can_only_destroy_an_opposing_flyer_once() {
    let mut g = scenario(Q);
    let giant = put(&mut g, Q, "Arbor Colossus", Battlefield);
    let own = put(&mut g, Q, "Wind Drake", Battlefield);
    let ground = put(&mut g, P, "Bear Cub", Battlefield);
    let fly = put(&mut g, P, "Serra Angel", Battlefield);
    let spare = put(&mut g, P, "Air Elemental", Battlefield);
    assert!(g.keywords(giant).contains(Keywords::REACH));
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 2, 4];
    reject(&mut g, ability(giant, 0));
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 3, 3];
    activate(&mut g, giant, 0, &[]);
    passes(&mut g);
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    reject(&mut g, target(own));
    reject(&mut g, target(ground));
    branch(&mut g, target(fly));
    settle(&mut g);
    assert_eq!(g.object_view(fly).zone, Graveyard);
    assert_eq!(stats(&g, giant), (9, 9));
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 3, 3];
    activate(&mut g, giant, 0, &[]);
    settle(&mut g);
    assert_eq!(g.object_view(spare).zone, Battlefield);
    assert_eq!(stats(&g, giant), (9, 9));
}

#[test]
fn nemesis_recounts_only_own_creature_cards_for_each_price() {
    let mut g = scenario(P);
    let snake = put(&mut g, P, "Nemesis of Mortals", Hand);
    put(&mut g, Q, "Bear Cub", Graveyard);
    put(&mut g, P, "Forest", Graveyard);
    for _ in 0..2 {
        put(&mut g, P, "Bear Cub", Graveyard);
    }
    g.state.players[P.index()].mana = [0, 0, 0, 0, 2, 1];
    assert!(!g.legal_actions().iter().any(|action| {
        matches!(
            action,
            Action::AnnounceCast { card }
                | Action::Cast { card, .. }
                | Action::BeginCast { card, .. } if *card == snake
        )
    }));
    g.state.players[P.index()].mana = [0, 0, 0, 0, 2, 2];
    cast(&mut g, snake, None);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, snake), (5, 5));
    for _ in 0..7 {
        put(&mut g, P, "Bear Cub", Graveyard);
    }
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    reject(&mut g, ability(snake, 0));
    g.state.players[P.index()].mana = [0, 0, 0, 0, 2, 0];
    activate(&mut g, snake, 0, &[]);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, snake), (10, 10));
    assert!(g.object_view(snake).monstrous);
}

#[test]
fn hydra_ignores_a_legal_counterspell_and_cannot_be_blocked_by_blue() {
    for x in [0, 3] {
        let mut g = scenario(P);
        let hydra = put(&mut g, P, "Mistcutter Hydra", Hand);
        let counter = put(&mut g, Q, "Counterspell", Hand);
        let blue = put(&mut g, Q, "Wind Drake", Battlefield);
        let green = put(&mut g, Q, "Bear Cub", Battlefield);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 1, x];
        cast_x(&mut g, hydra, x, &[]);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(hydra)));
        settle(&mut g);
        assert_eq!(g.object_view(counter).zone, Graveyard);
        if x == 0 {
            assert_eq!(g.object_view(hydra).zone, Graveyard);
            continue;
        }
        assert_eq!(g.object_view(hydra).zone, Battlefield);
        assert_eq!(stats(&g, hydra), (3, 3));
        assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 3);
        assert!(
            g.keywords(hydra)
                .contains(Keywords::HASTE.union(Keywords::PROTECTION_BLUE))
        );
        attackers(&mut g, &[hydra]);
        passes(&mut g);
        reject(&mut g, block(blue, hydra));
        branch(&mut g, block(green, hydra));
    }
}

#[test]
fn a_doubled_hydra_rejects_blue_spells_and_prevents_damage_from_a_blue_attacker() {
    let mut g = scenario(P);
    put(&mut g, P, "Doubling Season", Battlefield);
    let hydra = put(&mut g, P, "Mistcutter Hydra", Hand);
    let attacker = put(&mut g, Q, "Maritime Guard", Battlefield);
    let bounce = put(&mut g, Q, "Unsummon", Hand);
    cast_x(&mut g, hydra, 2, &[]);
    settle(&mut g);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 4);
    let mut try_bounce = g.clone();
    act(&mut try_bounce, Action::Pass);
    act(&mut try_bounce, Action::AnnounceCast { card: bounce });
    reject(&mut try_bounce, target(hydra));
    aim(&mut try_bounce, Target::Card(attacker));
    pay(&mut try_bounce);
    settle(&mut try_bounce);
    assert_eq!(try_bounce.object_view(attacker).zone, Hand);
    end(&mut g);
    attackers(&mut g, &[attacker]);
    passes(&mut g);
    act(&mut g, block(hydra, attacker));
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.object_view(attacker).zone, Graveyard);
    assert_eq!(g.object_view(hydra).damage, 0);
}

#[test]
fn polukranos_pays_double_x_and_the_doomed_creatures_strike_back() {
    let mut g = scenario(P);
    let hydra = put(&mut g, P, "Polukranos, World Eater", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 6];
    act(&mut g, ability(hydra, 0));
    reject(&mut g, Action::ChooseX { value: 4 });
    branch(&mut g, Action::ChooseX { value: 3 });
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    passes(&mut g);
    assert!(g.object_view(hydra).monstrous);
    assert_eq!(stats(&g, hydra), (8, 8));
    reject(&mut g, target(hydra));
    act(&mut g, target(bear));
    act(&mut g, target(giant));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
    branch(&mut g, Action::AllocateTargetAmount { amount: 2 });
    if g.target_amount_choice().is_some() {
        act(&mut g, Action::AllocateTargetAmount { amount: 1 });
    }
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Graveyard);
    assert_eq!(g.object_view(giant).damage, 1);
    assert_eq!(g.object_view(hydra).damage, 5);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 2];
    act(&mut g, ability(hydra, 0));
    act(&mut g, Action::ChooseX { value: 1 });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 1);
    assert_eq!(stats(&g, hydra), (8, 8));
}

#[test]
fn polis_crusher_protection_and_monster_trigger_check_the_damaged_player() {
    for monstrous in [false, true] {
        let mut g = scenario(P);
        let crusher = put(&mut g, P, "Polis Crusher", Battlefield);
        let mine = put(&mut g, P, "Glorious Anthem", Battlefield);
        let theirs = put(&mut g, Q, "Glorious Anthem", Battlefield);
        let foreign = put(&mut g, Q, "Forest", Battlefield);
        let aura = put(&mut g, P, "Angelic Gift", Hand);
        let mut protected = g.clone();
        put(&mut protected, P, "Bear Cub", Battlefield);
        act(&mut protected, Action::AnnounceCast { card: aura });
        reject(&mut protected, target(crusher));
        if monstrous {
            activate(&mut g, crusher, 0, &[]);
            settle(&mut g);
        }
        attackers(&mut g, &[crusher]);
        advance(&mut g, |g| {
            matches!(g.state.pending, Pending::Targets { .. }) || g.state.step == Step::EndCombat
        });
        if monstrous {
            reject(&mut g, target(mine));
            reject(&mut g, target(foreign));
            branch(&mut g, target(theirs));
            let mut moved = g.clone();
            moved.change_controller(moved.object_ref(theirs), P);
            settle(&mut moved);
            assert_eq!(moved.object_view(theirs).zone, Battlefield);
            let mut gone = g.clone();
            gone.move_object(crusher, Graveyard);
            gone.move_object(crusher, Battlefield);
            assert!(!gone.object_view(crusher).monstrous);
            settle(&mut gone);
            assert_eq!(gone.object_view(theirs).zone, Graveyard);
            settle(&mut g);
        }
        assert_eq!(
            g.object_view(theirs).zone,
            if monstrous { Graveyard } else { Battlefield }
        );
        assert_eq!(g.object_view(mine).zone, Battlefield);
    }
}
