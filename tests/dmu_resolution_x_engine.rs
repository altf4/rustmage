//! Variable generic payment can continue the same resolving ability or spell.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use support::*;

const END_STEP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayGenericX {
                maximum: Some(AmountValue::LifeGainedThisTurn),
                skip: 2,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

const LIBRARY_X: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MayPayGenericX {
                maximum: None,
                skip: 1,
            },
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::ResolutionManaPaid),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn maximum(game: &Game) -> u32 {
    let domain = game.x_choice().unwrap();
    assert_eq!(domain.intervals.len(), 1);
    assert_eq!(domain.intervals[0].minimum, 0);
    domain.intervals[0].maximum
}

#[test]
fn paid_x_uses_gross_life_gained_and_lets_owned_branches_decline_or_pay() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &END_STEP)]);
    let player = Player::P1;
    let mut game = scenario(player);
    game.gain_life(player, 4);
    game.lose_life(player, 3);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 6];
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    resolve_top(&mut game);

    let life = game.state.players[player.index()].life;
    let original = game.snapshot();
    assert_eq!(maximum(&game), 4);
    assert!(game.observe(player.other()).x_choice.is_none());
    assert!(!game.legal_actions().contains(&Action::Pass));
    reject(&mut game, Action::ChooseX { value: 5 });
    let amount = Action::ChooseX { value: 3 };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == amount)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, amount);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.hand_count(player), 0);
    assert_eq!(
        game.observe(player)
            .resolution_payment
            .unwrap()
            .cost
            .generic,
        3
    );
    assert!(!game.legal_actions().contains(&Action::Pass));
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    act(&mut indexed, Action::DeclineResolutionMana);
    assert_eq!(indexed.hand_count(player), 0);
    assert_eq!(indexed.state.players[player.index()].life, life);
    assert_eq!(indexed.state.players[player.index()].mana[5], 6);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert!(game.state.stack.is_empty());
    assert!(game.state.resolving.is_none());
    assert_eq!(game.hand_count(player), 3);
    assert_eq!(game.state.players[player.index()].life, life + 1);
    assert_eq!(game.state.players[player.index()].mana[5], 3);

    indexed.restore(&original).unwrap();
    act(&mut indexed, Action::DeclineResolutionMana);
    assert_eq!(indexed.state.players[player.index()].life, life);
    indexed.restore(&original).unwrap();
    act(&mut indexed, Action::ChooseX { value: 0 });
    assert_eq!(indexed.hand_count(player), 0);
    assert_eq!(indexed.state.players[player.index()].life, life + 1);
    assert_eq!(indexed.state.players[player.index()].mana[5], 6);
}

#[test]
fn positive_payment_can_use_a_powerstone_and_progress_directly_to_a_private_look() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &LIBRARY_X)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.create_tokens(player, Card::from_catalogue_id(6972), 1, false);
    let powerstone = game.controlled_token_ids(player).next().unwrap();
    let object = put(&mut game, player, "Opt", Zone::Hand);
    let first = put(&mut game, player, "Island", Zone::Library);
    let second = put(&mut game, player, "Plains", Zone::Library);
    cast(&mut game, object, None);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    resolve_top(&mut game);
    assert_eq!(maximum(&game), 2);
    act(&mut game, Action::ChooseX { value: 2 });
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == powerstone),
    );
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(game.object_view(object).zone, Zone::Stack);
    assert!(!game.legal_actions().contains(&Action::Pass));
    assert!(game.state.stack.is_empty());
    assert!(game.observe(player.other()).library_selection.is_none());
    let selection = game.observe(player).library_selection.unwrap();
    assert_eq!(selection.candidates.len(), 2);
    assert!(selection.candidates.contains(&game.object_ref(first)));
    assert!(selection.candidates.contains(&game.object_ref(second)));
    act(&mut game, Action::SelectLibrary { card: second });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].library[0], first);
    assert_eq!(game.object_view(object).zone, Zone::Graveyard);
    assert!(game.state.resolving.is_none());
}

#[test]
fn zero_life_gained_never_offers_a_positive_amount() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &END_STEP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    resolve_top(&mut game);
    assert_eq!(maximum(&game), 0);
    reject(&mut game, Action::ChooseX { value: 1 });
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.hand_count(player), 0);
    assert!(game.state.resolving.is_none());
}
