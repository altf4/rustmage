use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REDIRECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RedirectOpponentsTokenCreationThisTurn],
    ),
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DoubleControlledTokenCreationThisTurn],
    ),
    ..CardRules::EMPTY
};
const CLUE: Card = Card::from_catalogue_id(5296);
const CREATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: CLUE,
            amount: 2,
            tapped: true,
        }],
    ),
    ..CardRules::EMPTY
};

fn resolve_for(game: &mut Game, player: Player, card: Card) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    let id = spawn(game, player, card, Zone::Hand);
    cast(game, id, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn token_redirection_precedes_multipliers_and_commits_to_new_owner() {
    let opt = Card::from_name("Opt").unwrap();
    let consider = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &REDIRECT),
        (opt, &CREATE),
        (consider, &DOUBLE),
    ]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    resolve_for(&mut game, player, Card::Shock);
    resolve_for(&mut game, player, Card::Shock);
    resolve_for(&mut game, other, consider);
    resolve_for(&mut game, other, opt);

    assert_eq!(game.actor(), Some(other));
    let view = game.observe(other).replacement_choice.unwrap();
    assert!(view.resolved_token_effects.is_empty());
    assert_eq!(view.token_redirections.len(), 2);
    assert_eq!(
        game.legal_actions()
            .iter()
            .filter(|action| matches!(action, Action::ChooseResolvedTokenReplacement { .. }))
            .count(),
        2
    );
    let redirection = Action::ChooseResolvedTokenReplacement {
        effect: view.token_redirections[1].id,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == redirection)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(other, game.revision(), index).unwrap();
    act(&mut game, redirection);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    assert_eq!(game.controlled_token_ids(other).count(), 0);
    for token in game.controlled_token_ids(player) {
        let object = game.object_view(token);
        assert_eq!(object.owner, player);
        assert!(object.tapped);
    }
    assert!(game.state.players[player.index()].token_creation_attempted_this_turn);
    assert!(!game.state.players[other.index()].token_creation_attempted_this_turn);
    game.finish_cleanup();
    assert!(game.observe(player).token_redirections.is_empty());
}

#[test]
fn opposing_redirections_apply_once_before_the_original_players_multiplier() {
    let opt = Card::from_name("Opt").unwrap();
    let consider = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &REDIRECT),
        (opt, &CREATE),
        (consider, &DOUBLE),
    ]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    resolve_for(&mut game, player, Card::Shock);
    resolve_for(&mut game, other, Card::Shock);
    resolve_for(&mut game, player, consider);
    resolve_for(&mut game, player, opt);
    assert_eq!(game.controlled_token_ids(player).count(), 4);
    assert_eq!(game.controlled_token_ids(other).count(), 0);
    assert!(game.state.resolving.is_none());
}

#[test]
fn redirected_mobilize_tokens_are_tapped_but_do_not_attack_or_get_sacrificed_by_the_creator() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &REDIRECT)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    resolve_for(&mut game, other, Card::Shock);
    let commander = put(&mut game, player, "Voice of Victory", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: commander });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);

    assert_eq!(game.state.attackers.len(), 1);
    let redirected: Vec<_> = game.controlled_token_ids(other).collect();
    assert_eq!(redirected.len(), 2);
    assert!(redirected.iter().all(|&id| game.object_view(id).tapped));
    assert_eq!(game.controlled_token_ids(player).count(), 0);

    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].controller, player);
    settle(&mut game);
    assert!(redirected.iter().all(|&id| game.on_battlefield(id)));
}
