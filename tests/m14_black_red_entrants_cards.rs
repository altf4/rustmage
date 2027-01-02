//! Target timing, simultaneous tokens and damage attributed to the entering Dragon.
use crate::{
    activation,
    flows::{advance, resolve, tokens},
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*, rng::Rng};

#[test]
fn fleshpulper_must_target_a_small_creature_but_destruction_is_optional_at_resolution() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Fleshpulper Giant", Hand);
    let body = put(&mut g, P, "Bear Cub", Battlefield);
    let large = put(&mut g, Q, "Hill Giant", Battlefield);
    cast(&mut g, giant, None);
    passes(&mut g);
    assert_eq!(stats(&g, giant), (4, 4));
    reject(&mut g, target_card(large));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(body));
    assert_eq!(g.state.pending, Pending::Priority);
    let mut grown = g.clone();
    let response = put(&mut grown, P, "Giant Growth", Hand);
    cast(&mut grown, response, Some(Target::Card(body)));
    settle(&mut grown);
    assert_eq!(stats(&grown, body), (5, 5));
    g.move_object(giant, Exile);
    passes(&mut g);
    for accept in [false, true] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseOptional { accept });
        settle(&mut child);
        assert_eq!(child.on_battlefield(body), !accept);
    }
}

#[test]
fn molten_birth_flips_once_after_both_tokens_enter_and_the_ogre_grants_two_separate_bonuses() {
    let mut g = scenario(P);
    let ogre = put(&mut g, P, "Ogre Battledriver", Hand);
    cast(&mut g, ogre, None);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(stats(&g, ogre), (3, 3));
    assert!(!g.keywords(ogre).contains(Keywords::HASTE));
    let viper = put(&mut g, Q, "Ambush Viper", Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, viper, None);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(stats(&g, viper), (2, 1));
    let spell = put(&mut g, P, "Molten Birth", Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    for (seed, won) in [(0, true), (2, false)] {
        let mut child = g.clone();
        child.state.rng = Rng(seed);
        let mut after = child.state.rng;
        assert_eq!(after.below(2) == 1, won);
        branch(&mut child, Action::Pass);
        assert_eq!(child.state.rng, after);
        assert_eq!(
            child.object_view(spell).zone,
            if won { Hand } else { Graveyard }
        );
        assert_eq!(
            child.state.players[0].cards_entered_graveyard_this_turn,
            u64::from(!won)
        );

        let ids = tokens(&child, P, Card::from_catalogue_id(10915));
        assert_eq!(ids.len(), 2);
        for &id in &ids {
            assert_eq!(stats(&child, id), (1, 1));
            assert!(child.has_subtype(id, "Elemental"));
            assert_eq!(child.object_view(id).colors, colors::RED);
            assert!(!child.keywords(id).contains(Keywords::HASTE));
        }
        advance(&mut child, |g| g.state.pending == Pending::Priority);
        assert_eq!(child.state.stack.len(), 2);
        child.move_object(ogre, Exile);
        resolve(&mut child);
        advance(&mut child, |g| g.state.pending == Pending::Attackers);
        for &card in &ids {
            assert_eq!(stats(&child, card), (3, 1));
            assert!(child.keywords(card).contains(Keywords::HASTE));
            act(&mut child, Action::Attack { card });
        }
        act(&mut child, Action::FinishAttackers);
        advance(&mut child, |g| g.state.step == Step::Main2);
        assert_eq!(child.state.players[1].life, 14);
        child.finish_cleanup();
        for id in ids {
            assert_eq!(stats(&child, id), (1, 1));
            assert!(!child.keywords(id).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn scourge_counts_all_current_dragons_but_each_entrant_deals_its_own_damage() {
    let mut g = scenario(P);
    let dragon = put(&mut g, P, "Scourge of Valkas", Hand);
    let rival = put(&mut g, Q, "Shivan Dragon", Battlefield);
    cast(&mut g, dragon, None);
    passes(&mut g);
    assert_eq!(stats(&g, dragon), (4, 4));
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    aim(&mut g, Target::Card(rival));
    settle(&mut g);
    assert_eq!(g.object_view(rival).damage, 1);
    let mut pump = g.clone();
    pump.state.players[0].mana = [0, 0, 0, 2, 0, 0];
    for _ in 0..2 {
        act(&mut pump, activation(dragon, 0));
        pay(&mut pump);
    }
    settle(&mut pump);
    assert_eq!(pump.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&pump, dragon), (6, 4));
    pump.finish_cleanup();
    assert_eq!(stats(&pump, dragon), (4, 4));

    let core = put(&mut g, P, "Firdoch Core", Hand);
    cast(&mut g, core, None);
    passes(&mut g);
    assert!(!g.is_creature(core) && g.has_subtype(core, "Dragon"));
    aim(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);

    let mut egg_line = g.clone();
    let egg = put(&mut egg_line, P, "Dragon Egg", Hand);
    cast(&mut egg_line, egg, None);
    passes(&mut egg_line);
    aim(&mut egg_line, Target::Player(Q));
    settle(&mut egg_line);
    assert_eq!(egg_line.state.players[1].life, 15);
    let kill = put(&mut egg_line, P, "Murder", Hand);
    cast(&mut egg_line, kill, Some(Target::Card(egg)));
    passes(&mut egg_line);
    passes(&mut egg_line);
    assert_eq!(
        tokens(&egg_line, P, Card::from_catalogue_id(11894)).len(),
        1
    );
    aim(&mut egg_line, Target::Player(Q));
    settle(&mut egg_line);
    assert_eq!(egg_line.state.players[1].life, 12);

    let entrant = put(&mut g, P, "Dragon Hatchling", Hand);
    cast(&mut g, entrant, None);
    passes(&mut g);
    aim(&mut g, Target::Player(Q));
    let justice = put(&mut g, P, "Swift Justice", Hand);
    cast(&mut g, justice, Some(Target::Card(entrant)));
    passes(&mut g);
    assert!(g.keywords(entrant).contains(Keywords::LIFELINK));
    assert!(!g.keywords(dragon).contains(Keywords::LIFELINK));
    let mut remains = g.clone();
    settle(&mut remains);
    assert_eq!(
        (remains.state.players[0].life, remains.state.players[1].life),
        (23, 15)
    );
    let bounce = put(&mut g, P, "Unsummon", Hand);
    cast(&mut g, bounce, Some(Target::Card(entrant)));
    settle(&mut g);
    assert_eq!(g.object_view(entrant).zone, Hand);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (22, 16));
}
