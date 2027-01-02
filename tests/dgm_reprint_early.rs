//! Interaction cases supplementing existing Pauper proofs for the shared definitions.
use crate::{
    flows::{self, advance},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

const AJANI: &str = "Ajani, Caller of the Pride";

#[test]
fn gatekeepers_recheck_the_number_of_gates_and_their_effects_have_independent_durations() {
    for name in [
        "Sunspire Gatekeepers",
        "Opal Lake Gatekeepers",
        "Ubul Sar Gatekeepers",
        "Smelt-Ward Gatekeepers",
        "Saruli Gatekeepers",
    ] {
        let mut g = scenario(P);
        put(&mut g, P, "Boros Guildgate", Battlefield);
        let gate = put(&mut g, P, "Azorius Guildgate", Battlefield);
        put(&mut g, Q, "Dimir Guildgate", Battlefield);
        let foe = put(&mut g, Q, "Shimmerscale Drake", Battlefield);
        g.state.objects[foe as usize].tapped = true;
        let keeper = put(&mut g, P, name, Hand);
        cast(&mut g, keeper, None);
        passes(&mut g);
        if matches!(name, "Ubul Sar Gatekeepers" | "Smelt-Ward Gatekeepers") {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(keeper),
                },
            );
            aim(&mut g, Target::Card(foe));
        }
        assert_eq!(g.state.stack.len(), 1, "{name}");
        let knight = Card::from_catalogue_id(16001);
        let mut lost = g.clone();
        lost.move_object(gate, Graveyard);
        settle(&mut lost);
        assert_eq!(lost.state.players[0].life, 20);
        assert_eq!(lost.state.players[0].cards_drawn_this_turn, 0);
        assert!(flows::tokens(&lost, P, knight).is_empty());
        assert_eq!(lost.object_view(foe).controller, Q);
        assert!(lost.object_view(foe).tapped);
        assert_eq!(stats(&lost, foe), (3, 4));
        if name == "Opal Lake Gatekeepers" {
            passes(&mut g);
            let mut decline = g.clone();
            branch(&mut decline, Action::ChooseOptional { accept: false });
            settle(&mut decline);
            assert_eq!(decline.state.players[0].cards_drawn_this_turn, 0);
            branch(&mut g, Action::ChooseOptional { accept: true });
        }
        settle(&mut g);
        match name {
            "Sunspire Gatekeepers" => assert_eq!(flows::tokens(&g, P, knight).len(), 1),
            "Opal Lake Gatekeepers" => assert_eq!(g.state.players[0].cards_drawn_this_turn, 1),
            "Saruli Gatekeepers" => assert_eq!(g.state.players[0].life, 27),
            "Ubul Sar Gatekeepers" => assert_eq!(stats(&g, foe), (1, 2)),
            _ => {
                assert_eq!(g.object_view(foe).controller, P);
                assert!(!g.object_view(foe).tapped);
                assert!(g.keywords(foe).contains(Keywords::HASTE));
            }
        }
        g.state.step = Step::Cleanup;
        g.finish_cleanup();
        assert_eq!(stats(&g, foe), (3, 4));
        assert_eq!(g.object_view(foe).controller, Q);
        assert!(!g.keywords(foe).contains(Keywords::HASTE));
    }
}

#[test]
fn battalion_counts_attackers_across_defenders_at_declaration() {
    let mut g = scenario(P);
    let dog = put(&mut g, P, "Boros Mastiff", Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Battlefield);
    let walker = put(&mut g, Q, AJANI, Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: dog });
    act(&mut g, Action::Attack { card: cub });
    let defender = g.object_ref(walker);
    branch(
        &mut g,
        Action::AttackPlaneswalker {
            card: bear,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(cub, Graveyard);
    settle(&mut g);
    assert!(g.keywords(dog).contains(Keywords::LIFELINK));
    advance(&mut g, |g| g.state.players[0].life == 22);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
}

#[test]
fn awe_for_the_guilds_rechecks_colors_at_block_declaration() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Awe for the Guilds", Hand);
    let attacker = put(&mut g, P, "Hill Giant", Battlefield);
    let changed = put(&mut g, Q, "Bear Cub", Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Battlefield);
    let mono = put(&mut g, Q, "Grizzly Bears", Battlefield);
    cast(&mut g, spell, None);
    settle(&mut g);
    g.set_color_effects(
        &[changed],
        colors::GREEN | colors::RED,
        AnimationDuration::EndOfTurn,
    );
    flows::attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: mono,
        },
    );
    for blocker in [artifact, changed] {
        branch(&mut g, Action::Block { attacker, blocker });
    }
}

#[test]
fn punish_the_enemy_retains_each_legal_target_when_the_other_leaves() {
    let mut g = scenario(P);
    let walker = put(&mut g, Q, AJANI, Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    let creature = put(&mut g, Q, "Shivan Dragon", Battlefield);
    let spell = put(&mut g, P, "Punish the Enemy", Hand);
    announce(
        &mut g,
        spell,
        &[Target::Card(walker), Target::Card(creature)],
    );
    let mut left = g.clone();
    left.move_object(creature, Graveyard);
    settle(&mut left);
    assert_eq!(left.counter_count(walker, CounterKind::Loyalty), 3);
    g.move_object(walker, Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(creature).damage, 3);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn losing_the_last_counter_in_response_prevents_both_sides_of_the_fight() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Hill Giant", Battlefield);
    let foe = put(&mut g, Q, "Shivan Dragon", Battlefield);
    let spell = put(&mut g, P, "Mutant's Prey", Hand);
    g.add_counter(ally, CounterKind::PlusOne, 1);
    announce(&mut g, spell, &[Target::Card(ally), Target::Card(foe)]);
    g.set_counters(ally, Counters::default());
    settle(&mut g);
    for id in [ally, foe] {
        assert_eq!(g.object_view(id).zone, Battlefield);
        assert_eq!(g.object_view(id).damage, 0);
    }
}

#[test]
fn riot_control_counts_on_resolution_and_only_prevents_damage_through_cleanup() {
    let mut g = scenario(P);
    put(&mut g, P, "Shivan Dragon", Battlefield);
    put(&mut g, Q, "Grizzly Bears", Battlefield);
    let spell = put(&mut g, P, "Riot Control", Hand);
    cast(&mut g, spell, None);
    put(&mut g, Q, "Bear Cub", Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.pending == Pending::Priority
    });
    g.state.players[1].mana[3] = 1;
    let shock = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn uncovered_clues_reveals_the_chosen_split_card_but_never_the_declined_spell() {
    let mut g = scenario(P);
    let below = put(&mut g, P, "Lightning Strike", Library);
    let miss = put(&mut g, P, "Bear Cub", Library);
    let land = put(&mut g, P, "Island", Library);
    let declined = put(&mut g, P, "Divination", Library);
    let split = put(&mut g, P, "Fire // Ice", Library);
    let spell = put(&mut g, P, "Uncovered Clues", Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 4);
    assert!(g.observe(Q).library_selection.is_none());
    for card in [below, miss, land] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    branch(&mut g, Action::SelectLibrary { card: split });
    assert!(
        g.legal_actions()
            .contains(&Action::SelectLibrary { card: declined })
    );
    branch(&mut g, Action::FinishLibrarySelection);
    for _ in 0..3 {
        let Some(action) = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::OrderLibraryBottom { .. }))
        else {
            break;
        };
        branch(&mut g, action);
    }
    settle(&mut g);
    assert_eq!(g.object_view(split).zone, Hand);
    let other = g.observe(Q);
    assert!(other.known_hand.contains(&g.object_ref(split)));
    assert!(!other.known_hand.contains(&g.object_ref(declined)));
    assert_eq!(g.state.players[0].library.last(), Some(&below));
    for id in [miss, land, declined] {
        assert!(
            g.state.players[0]
                .library
                .iter()
                .take(3)
                .any(|&card| card == id)
        );
    }
}
