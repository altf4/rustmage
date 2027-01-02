//! Cast events, repeated payments and changing block restrictions.
use crate::{
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn dragon_hatchling_spends_each_red_mana_for_power_only() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Dragon Hatchling", Hand);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(stats(&g, card), (0, 1));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    let pump = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[0].mana = [0, 0, 0, 2, 0, 0];
    for _ in 0..2 {
        branch(&mut g, pump.clone());
        pay(&mut g);
    }
    assert_eq!(stats(&g, card), (0, 1));
    reject(&mut g, pump);
    for n in [1, 2] {
        passes(&mut g);
        assert_eq!(stats(&g, card), (n, 1));
    }
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, card), (0, 1));
    assert!(g.keywords(card).contains(Keywords::FLYING));
}

fn to_blocks(g: &mut Game, attacker: CardId) {
    attack(g, attacker);
    advance(g, |s| s.state.pending == Pending::Blockers);
    assert_eq!(g.actor(), Some(Q));
}

fn to_next_blocks(g: &mut Game, attacker: CardId) {
    act(g, Action::FinishBlockers);
    advance(g, |s| s.state.pending == Pending::Attackers);
    assert_eq!(g.actor(), Some(Q));
    act(g, Action::FinishAttackers);
    to_blocks(g, attacker);
}

#[test]
fn goblin_shortcutter_stops_only_the_chosen_blocker_for_one_turn() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    let goblin = put(&mut g, P, "Goblin Shortcutter", Hand);
    cast(&mut g, goblin, None);
    passes(&mut g);
    assert_eq!(stats(&g, goblin), (2, 1));
    assert!(g.observe(Q).actions.is_empty());
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(blocker),
        },
    );
    settle(&mut g);
    to_blocks(&mut g, attacker);
    let chosen = Action::Block { blocker, attacker };
    reject(&mut g, chosen.clone());
    assert!(g.legal_actions().contains(&Action::Block {
        blocker: other,
        attacker
    }));
    to_next_blocks(&mut g, attacker);
    branch(&mut g, chosen);
}

#[test]
fn seismic_stomp_checks_flying_on_late_and_existing_blockers_at_declaration() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let flight = put(&mut g, P, "Flight", Hand);
    cast(&mut g, flight, Some(Target::Card(bear)));
    settle(&mut g);
    let spell = put(&mut g, P, "Seismic Stomp", Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    act(&mut g, Action::Pass);
    let late = put(&mut g, Q, "Ambush Viper", Hand);
    cast(&mut g, late, None);
    settle(&mut g);
    let block = |blocker| Action::Block { blocker, attacker };
    let mut unchanged = g.clone();
    to_blocks(&mut unchanged, attacker);
    reject(&mut unchanged, block(late));
    branch(&mut unchanged, block(bear));

    let remove = put(&mut g, P, "Disenchant", Hand);
    cast(&mut g, remove, Some(Target::Card(flight)));
    settle(&mut g);
    let jump = put(&mut g, P, "Jump", Hand);
    cast(&mut g, jump, Some(Target::Card(late)));
    settle(&mut g);
    to_blocks(&mut g, attacker);
    reject(&mut g, block(bear));
    assert!(g.legal_actions().contains(&block(late)));
    to_next_blocks(&mut g, attacker);
    assert!(!g.keywords(late).contains(Keywords::FLYING));
    assert!(g.legal_actions().contains(&block(late)));
    branch(&mut g, block(bear));
}

#[test]
fn mindsparker_triggers_once_for_a_two_color_veto_and_ignores_its_own_spell() {
    let mut g = scenario(P);
    put(&mut g, Q, "Leyline of Sanctity", Battlefield);
    let creature = put(&mut g, P, "Mindsparker", Hand);
    cast(&mut g, creature, None);
    settle(&mut g);
    assert_eq!(stats(&g, creature), (3, 2));
    assert!(g.keywords(creature).contains(Keywords::FIRST_STRIKE));
    let draw = put(&mut g, P, "Divination", Hand);
    cast(&mut g, draw, None);
    assert_eq!(g.state.stack.len(), 1);
    act(&mut g, Action::Pass);
    let veto = put(&mut g, Q, "Dovin's Veto", Hand);
    cast(&mut g, veto, Some(Target::Spell(draw)));
    assert_eq!(g.state.stack.len(), 3);
    let trigger = &g.state.stack[2];
    assert_eq!(trigger.controller, P);
    assert_eq!(trigger.source.unwrap().object, g.object_ref(creature));
    assert!(trigger.targets.is_empty());
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 18));
}

#[test]
fn mindsparker_punishes_a_countered_instant_and_a_copied_sorcery_once_each() {
    let mut g = scenario(Q);
    put(&mut g, P, "Mindsparker", Battlefield);
    let angel = put(&mut g, Q, "Serra Angel", Hand);
    cast(&mut g, angel, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let white = put(&mut g, Q, "Revitalize", Hand);
    cast(&mut g, white, None);
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    let negate = put(&mut g, P, "Negate", Hand);
    cast(&mut g, negate, Some(Target::Spell(white)));
    passes(&mut g);
    assert_eq!(g.object_view(white).zone, Graveyard);
    assert_eq!(g.state.players[1].life, 20);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);

    let double = put(&mut g, Q, "Doublecast", Hand);
    cast(&mut g, double, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let blue = put(&mut g, Q, "Divination", Hand);
    cast(&mut g, blue, None);
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 4);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 16));
}

#[test]
fn wild_guess_discards_before_priority_and_its_copy_draws_without_a_second_cost() {
    let mut g = scenario(P);
    let double = put(&mut g, P, "Doublecast", Hand);
    cast(&mut g, double, None);
    settle(&mut g);
    let card = put(&mut g, P, "Wild Guess", Hand);
    let start = Action::AnnounceCast { card };
    g.state.players[0].mana = [0, 0, 0, 2, 0, 0];
    reject(&mut g, start.clone());
    let discard = put(&mut g, P, "Mountain", Hand);
    branch(&mut g, start);
    assert!(g.observe(Q).actions.is_empty());
    let object = g.object_ref(discard);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(discard).zone, Graveyard);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert!(g.state.stack.last().unwrap().is_copy);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    passes(&mut g);
    assert_eq!(g.hand_count(P), 2);
    passes(&mut g);
    assert_eq!(g.hand_count(P), 4);
    assert_eq!(g.object_view(card).zone, Graveyard);
}
