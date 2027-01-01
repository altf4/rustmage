//! Timing of devotion, creature type changes and per-entrant triggers.
use crate::{
    flows::{advance, announce_activation, attack, resolve, start_step},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

const EREBOS: &str = "Erebos, God of the Dead";
const PURPHOROS: &str = "Purphoros, God of the Forge";

#[test]
fn mono_colored_gods_count_their_own_symbol_and_retain_indestructible() {
    for (god, provider, size) in [
        (EREBOS, "Walking Corpse", (5, 7)),
        (PURPHOROS, "Hill Giant", (6, 5)),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, god, Hand);
        assert!(g.object_view(id).is_creature());
        for _ in 0..3 {
            put(&mut g, P, provider, Battlefield);
        }
        put(&mut g, Q, provider, Battlefield);
        cast(&mut g, id, None);
        assert!(g.object_view(id).is_creature());
        settle(&mut g);
        assert_eq!(g.object_view(id).kinds, ENCHANTMENT_KIND);
        assert!(!g.has_subtype(id, "God"));
        assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
        let fifth = put(&mut g, P, provider, Battlefield);
        assert_eq!(g.object_view(id).kinds, CREATURE_KIND | ENCHANTMENT_KIND);
        assert!(g.has_subtype(id, "God"));
        assert_eq!(stats(&g, id), size);
        assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
        g.move_object(fifth, Exile);
        assert_eq!(g.object_view(id).kinds, ENCHANTMENT_KIND);
        assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}

#[test]
fn erebos_pays_life_up_front_and_cannot_pay_more_than_its_controllers_life() {
    let mut g = scenario(P);
    let god = put(&mut g, P, EREBOS, Battlefield);
    let mut low = g.clone();
    low.state.players[P.index()].life = 1;
    reject(
        &mut low,
        Action::AnnounceActivate {
            card: god,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    announce_activation(&mut g, god, 0);
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 1],
        },
    );
    assert_eq!(g.state.players[P.index()].life, 18);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    let mut countered = g.clone();
    let ability = g.state.stack[0].id;
    act(&mut countered, Action::Pass);
    let counter = put(&mut countered, Q, "Disallow", Hand);
    cast(&mut countered, counter, Some(Target::Stack(ability)));
    settle(&mut countered);
    assert!(countered.state.stack.is_empty());
    assert_eq!(countered.object_view(god).zone, Battlefield);
    assert_eq!(countered.state.players[P.index()].life, 18);
    assert_eq!(countered.state.players[P.index()].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn harpy_flies_over_ground_blockers_and_erebos_stops_only_opposing_lifelink() {
    for (owner, expected) in [(P, 22), (Q, 20)] {
        let mut g = scenario(P);
        put(&mut g, owner, EREBOS, Battlefield);
        let harpy = put(&mut g, P, "Insatiable Harpy", Battlefield);
        let bear = put(&mut g, Q, "Bear Cub", Battlefield);
        let flyer = put(&mut g, Q, "Wind Drake", Battlefield);
        assert_eq!(stats(&g, harpy), (2, 2));
        assert!(
            g.keywords(harpy)
                .contains(Keywords::FLYING.union(Keywords::LIFELINK))
        );
        attack(&mut g, harpy);
        advance(&mut g, |s| s.state.pending == Pending::Blockers);
        reject(
            &mut g,
            Action::Block {
                blocker: bear,
                attacker: harpy,
            },
        );
        act(
            &mut g.clone(),
            Action::Block {
                blocker: flyer,
                attacker: harpy,
            },
        );
        advance(&mut g, |s| s.state.step == Step::Main2);
        assert_eq!(g.state.players[P.index()].life, expected);
        assert_eq!(g.state.players[Q.index()].life, 18);
    }
}

#[test]
fn overlord_counts_live_devotion_and_each_harpy_triggers_purphoros() {
    let mut g = scenario(P);
    let god = put(&mut g, P, PURPHOROS, Hand);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 20);
    put(&mut g, P, "Walking Corpse", Battlefield);
    let enemy = put(&mut g, Q, "Walking Corpse", Battlefield);
    let demon = put(&mut g, P, "Abhorrent Overlord", Hand);
    cast(&mut g, demon, None);
    resolve(&mut g);
    assert_eq!(stats(&g, demon), (6, 6));
    assert!(g.keywords(demon).contains(Keywords::FLYING));
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 3);
    for &token in &tokens {
        assert_eq!(g.object_view(token).kinds, CREATURE_KIND);
        assert_eq!(g.object_view(token).colors, colors::BLACK);
        assert!(g.has_subtype(token, "Harpy"));
        assert_eq!(stats(&g, token), (1, 1));
        assert!(g.keywords(token).contains(Keywords::FLYING));
    }
    assert_eq!(g.state.players[Q.index()].life, 12);
    g.state.active = Q;
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.state.active = P;
    start_step(&mut g, Step::Upkeep);
    passes(&mut g);
    for id in [god, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    let object = g.object_ref(tokens[1]);
    branch(&mut g, Action::Sacrifice { object });
    assert_eq!(g.controlled_token_ids(P).count(), 2);
    assert!(g.on_battlefield(demon));
}

#[test]
fn overlord_can_make_no_harpies_and_must_sacrifice_itself_when_alone() {
    let mut g = scenario(P);
    let demon = put(&mut g, P, "Abhorrent Overlord", Hand);
    cast(&mut g, demon, None);
    passes(&mut g);
    g.move_object(demon, Graveyard);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 0);

    let mut g = scenario(P);
    let alone = put(&mut g, P, "Abhorrent Overlord", Battlefield);
    start_step(&mut g, Step::Upkeep);
    passes(&mut g);
    if g.on_battlefield(alone) {
        let object = g.object_ref(alone);
        branch(&mut g, Action::Sacrifice { object });
    }
    assert_eq!(g.object_view(alone).zone, Graveyard);
}

#[test]
fn purphoros_pumps_only_the_team_present_as_the_ability_resolves() {
    let mut g = scenario(P);
    let god = put(&mut g, P, PURPHOROS, Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    for _ in 0..2 {
        put(&mut g, P, "Ember Swallower", Battlefield);
    }
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    announce_activation(&mut g, god, 0);
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, god), (7, 5));
    assert_eq!(stats(&g, bear), (3, 2));
    assert_eq!(stats(&g, enemy), (3, 3));
    let late = put(&mut g, P, "Bear Cub", Hand);
    cast(&mut g, late, None);
    settle(&mut g);
    assert_eq!(stats(&g, late), (2, 2));
    assert_eq!(g.state.players[Q.index()].life, 18);
    start_step(&mut g, Step::End);
    passes(&mut g);
    assert_eq!(stats(&g, god), (6, 5));
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn fanatic_recounts_live_red_symbols_and_uses_last_known_lifelink() {
    let mut g = scenario(P);
    put(&mut g, P, "Whip of Erebos", Battlefield);
    let provider = put(&mut g, P, "Ember Swallower", Battlefield);
    put(&mut g, Q, "Ember Swallower", Battlefield);
    let fanatic = put(&mut g, P, "Fanatic of Mogis", Hand);
    cast(&mut g, fanatic, None);
    passes(&mut g);
    assert_eq!(stats(&g, fanatic), (4, 2));
    for (remove, damage) in [(None, 3), (Some(provider), 1), (Some(fanatic), 2)] {
        let mut child = g.clone();
        if let Some(id) = remove {
            child.move_object(id, Exile);
        }
        settle(&mut child);
        assert_eq!(child.state.players[Q.index()].life, 20 - damage);
        assert_eq!(child.state.players[P.index()].life, 20 + damage);
    }
}

#[test]
fn marauder_locks_its_target_cap_then_gives_survivors_haste_and_intimidate() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Battlefield);
    let provider = put(&mut g, P, "Insatiable Harpy", Battlefield);
    let source = put(&mut g, P, "Mogis's Marauder", Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    assert_eq!(stats(&g, source), (2, 2));
    assert_eq!(g.state.announcing.as_ref().unwrap().spec.max, 3);
    let mut none = g.clone();
    branch(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert!(!none.keywords(source).contains(Keywords::HASTE));
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    branch(&mut g, target(source));
    reject(&mut g, target(source));
    act(&mut g, target(ally));
    act(&mut g, target(blocker));
    reject(&mut g, target(artifact));
    g.move_object(provider, Exile);
    let mut stale = g.clone();
    stale.move_object(ally, Exile);
    stale.move_object(ally, Battlefield);
    settle(&mut stale);
    assert!(!stale.keywords(ally).contains(Keywords::HASTE));
    assert!(stale.keywords(source).contains(Keywords::HASTE));
    settle(&mut g);
    for id in [source, ally, blocker] {
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    assert!(!g.can_block_pair(blocker, ally));
    attack(&mut g, source);
    advance(&mut g, |s| s.state.pending == Pending::Blockers);
    let block = Action::Block {
        blocker,
        attacker: source,
    };
    reject(&mut g, block.clone());
    branch(
        &mut g.clone(),
        Action::Block {
            blocker: artifact,
            attacker: source,
        },
    );

    // Let the hasty attack through. The same blocker gets a fresh chance on P's next turn.
    advance(&mut g, |s| s.state.active == Q);
    assert!(!g.keywords(source).contains(Keywords::HASTE));
    advance(&mut g, |s| s.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |s| s.state.active == P);
    attack(&mut g, source);
    advance(&mut g, |s| s.state.pending == Pending::Blockers);
    branch(&mut g, block);
}
