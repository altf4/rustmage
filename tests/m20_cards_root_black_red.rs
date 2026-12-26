//! Core Set 2020 combat modifiers and black creature resource scenarios.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

#[test]
fn savage_gorger_needs_opponent_life_loss_at_its_controllers_end_step() {
    let mut original = scenario(P);
    let gorger = put(&mut original, P, "Savage Gorger", Zone::Battlefield);
    assert!(original.keywords(gorger).contains(Keywords::FLYING));

    for (damaged, expected) in [(P, 0), (Q, 1)] {
        let mut game = original.clone();
        cast_named(&mut game, "Shock", Some(Target::Player(damaged)));
        settle(&mut game);
        game.gain_life(damaged, 2);
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(gorger, CounterKind::PlusOne), 0);
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(gorger, CounterKind::PlusOne), expected);
    }
}

#[test]
fn scampering_scorcher_gives_haste_to_current_own_elementals_until_cleanup() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Chandra's Embercat", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Chandra's Embercat", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let scorcher = cast_named(&mut game, "Scampering Scorcher", None);
    settle(&mut game);

    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for &token in &tokens {
        assert_eq!(game.object_view(token).card, Card::from_catalogue_id(10915));
        assert_eq!(stats(&game, token), (1, 1));
        assert!(game.has_subtype(token, "Elemental"));
        assert_eq!(game.object_view(token).colors, 8);
    }
    for creature in tokens.iter().copied().chain([scorcher, own]) {
        assert!(game.keywords(creature).contains(Keywords::HASTE));
    }
    for creature in [enemy, bear] {
        assert!(!game.keywords(creature).contains(Keywords::HASTE));
    }
    game.finish_cleanup();
    for creature in tokens.into_iter().chain([scorcher, own]) {
        assert!(game.on_battlefield(creature));
        assert!(!game.keywords(creature).contains(Keywords::HASTE));
    }
}

#[test]
fn show_of_valor_and_uncaged_fury_apply_their_distinct_temporary_modifiers() {
    for (spell, expected_stats, double_strike) in [
        ("Show of Valor", (4, 6), false),
        ("Uncaged Fury", (3, 3), true),
    ] {
        let mut game = scenario(P);
        let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let untouched = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        cast_named(&mut game, spell, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(stats(&game, creature), expected_stats);
        assert_eq!(
            game.keywords(creature).contains(Keywords::DOUBLE_STRIKE),
            double_strike
        );
        assert_eq!(stats(&game, untouched), (2, 2));
        game.finish_cleanup();
        assert_eq!(stats(&game, creature), (2, 2));
        assert!(!game.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
    }
}

#[test]
fn soul_salvage_can_choose_zero_and_returns_the_surviving_distinct_creature_target() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, P, "Soul Salvage", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut empty = game.clone();
    act(&mut empty, Action::FinishTargets);
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.object_view(first).zone, Zone::Graveyard);

    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    reject(&mut game, target(land));
    reject(&mut game, target(enemy));
    act(&mut game, target(first));
    reject(&mut game, target(first));
    act(&mut game, target(second));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    game.move_object(first, Zone::Exile);
    game.move_object(first, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
}

#[test]
fn thirsting_bloodlord_boosts_other_matching_creatures_under_its_current_controller() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Blood Burglar", Zone::Battlefield);
    let foe = put(&mut game, Q, "Blood Burglar", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let lord = cast_named(&mut game, "Thirsting Bloodlord", None);
    settle(&mut game);
    assert_eq!(stats(&game, own), (3, 3));
    assert_eq!(stats(&game, foe), (2, 2));
    assert_eq!(stats(&game, lord), (3, 3));
    assert_eq!(stats(&game, bear), (2, 2));

    game.change_controller(game.object_ref(lord), Q);
    assert_eq!(stats(&game, own), (2, 2));
    assert_eq!(stats(&game, foe), (3, 3));
    game.move_object(lord, Zone::Graveyard);
    assert_eq!(stats(&game, foe), (2, 2));
}

#[test]
fn unchained_berserker_gets_power_while_attacking_and_cannot_be_blocked_by_white() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Unchained Berserker", Zone::Battlefield);
    let other_attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let white = put(&mut game, Q, "Healer's Hawk", Zone::Battlefield);
    let green = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, source), (1, 1));
    assert!(game.keywords(source).contains(Keywords::PROTECTION_WHITE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(
        &mut game,
        Action::Attack {
            card: other_attacker,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert_eq!(stats(&game, source), (3, 1));
    assert_eq!(stats(&game, other_attacker), (2, 2));
    pass_pair(&mut game);
    let block = |blocker| Action::Block {
        blocker,
        attacker: source,
    };
    reject(&mut game, block(white));
    act(&mut game, block(green));
}

#[test]
fn undead_servant_includes_itself_if_it_dies_before_its_entry_trigger_resolves() {
    let mut game = scenario(P);
    put(&mut game, P, "Undead Servant", Zone::Graveyard);
    put(&mut game, Q, "Undead Servant", Zone::Graveyard);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let entrant = cast_named(&mut game, "Undead Servant", None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, entrant), (3, 2));
    let mut surviving = game.clone();
    settle(&mut surviving);
    assert_eq!(surviving.controlled_token_ids(P).count(), 1);

    cast_named(&mut game, "Shock", Some(Target::Card(entrant)));
    settle(&mut game);
    assert_eq!(game.object_view(entrant).zone, Zone::Graveyard);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(stats(&game, token), (2, 2));
        assert!(game.has_subtype(token, "Zombie"));
        assert_eq!(game.object_view(token).colors, 4);
    }
}

#[test]
fn wildfire_elemental_boosts_the_team_once_per_opponent_damage_event() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Wildfire Elemental", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    for (player, bonus) in [(P, 0), (Q, 1), (Q, 2)] {
        cast_named(&mut game, "Shock", Some(Target::Player(player)));
        settle(&mut game);
        assert_eq!(stats(&game, source), (3 + bonus, 3));
        assert_eq!(stats(&game, ally), (2 + bonus, 2));
        assert_eq!(stats(&game, enemy), (2, 2));
    }
    game.finish_cleanup();
    assert_eq!(stats(&game, source), (3, 3));
    assert_eq!(stats(&game, ally), (2, 2));
}

#[test]
fn yaroks_fenlurker_makes_the_opponent_choose_their_exiled_card_in_private() {
    let mut game = scenario(P);
    let exiled = put(&mut game, Q, "Forest", Zone::Hand);
    let kept = put(&mut game, Q, "Shock", Zone::Hand);
    let own = put(&mut game, P, "Forest", Zone::Hand);
    let source = cast_named(&mut game, "Yarok's Fenlurker", None);
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert!(
        game.observe(P)
            .objects
            .iter()
            .all(|object| object.id != exiled && object.id != kept)
    );
    let object = game.object_ref(own);
    reject(&mut game, Action::SelectResolutionExile { object });
    let object = game.object_ref(exiled);
    act(&mut game, Action::SelectResolutionExile { object });
    assert_eq!(game.object_view(exiled).zone, Zone::Exile);
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    assert_eq!(game.object_view(own).zone, Zone::Hand);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, source), (2, 2));
    game.finish_cleanup();
    assert_eq!(stats(&game, source), (1, 1));
}
