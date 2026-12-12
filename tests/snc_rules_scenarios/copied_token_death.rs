//! A copied token's acquired death ability is independent of its delayed sacrifice.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 0,
    other: true,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));
const CREATOR: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TARGET,
        program: &[
            Instruction::CreateTargetCopiesWithDeathTriggerAndDelayedSacrifice {
                amount: 1,
                keywords: Keywords::HASTE,
                death_trigger: 0,
            },
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const ORDINARY_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET,
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleTokens { effects_only: true };
const DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DOG: Card = Card::from_catalogue_id(5256);
const REPLACE: ReplacementSpec = ReplacementSpec::MayReplaceTokensWithOneOf(&[DOG]);
const SUBSTITUTER: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REPLACE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REPLACE],
        ..CardExtras::EMPTY
    },
    ..DOUBLER
};

fn start_copy(game: &mut Game, source: CardId, target: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn each_doubled_token_gains_an_exact_death_trigger_its_copies_do_not_inherit() {
    let player = Player::P0;
    let doubler = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &CREATOR),
        (Card::Divination, &ORDINARY_COPY),
        (doubler, &DOUBLER),
    ]);
    let mut game = scenario(player);
    let doubling_source = spawn(&mut game, player, doubler, Zone::Battlefield);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    start_copy(&mut game, source, target);
    settle(&mut game);

    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 2);
    for &card in &tokens {
        assert!(game.keywords(card).contains(Keywords::HASTE));
        assert!(
            game.observe(player)
                .temporary_abilities
                .iter()
                .any(|grant| {
                    grant.recipient == game.object_ref(card)
                        && grant.grantor == game.object_ref(source)
                        && grant.permanent
                })
        );
    }
    game.move_object(doubling_source, Zone::Graveyard);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(tokens[0])));
    settle(&mut game);
    let recopy = game
        .controlled_token_ids(player)
        .find(|id| !tokens.contains(id))
        .unwrap();
    assert!(!game.keywords(recopy).contains(Keywords::HASTE));
    assert_eq!(game.observe(player).temporary_abilities.len(), 2);
    game.move_object(recopy, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    game.move_object(source, Zone::Graveyard);
    game.record_control(game.object_ref(tokens[0]), player.other(), None);
    game.state.step = Step::Main2;
    pass_pair(&mut game);
    assert!(
        game.state
            .stack
            .iter()
            .any(|item| item.kind == StackKind::DelayedSacrifice)
    );
    settle(&mut game);
    assert!(!game.on_battlefield(tokens[1]));
    assert!(game.on_battlefield(tokens[0]));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    game.move_object(tokens[0], Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.state.players[player.other().index()].cards_drawn_this_turn,
        1
    );
    assert!(game.observe(player).temporary_abilities.is_empty());
}

#[test]
fn death_grant_applies_before_sba_and_follows_a_replaced_token_recipe() {
    let player = Player::P0;
    let substituter = Card::from_name("Impact Tremors").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &CREATOR), (substituter, &SUBSTITUTER)]);
    let mut game = scenario(player);
    spawn(&mut game, player, substituter, Zone::Battlefield);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let target = put(&mut game, player, "Wildwood Scourge", Zone::Battlefield);
    game.add_counter(target, CounterKind::PlusOne, 1);
    start_copy(&mut game, source, target);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Replacement { player });

    let saved = game.snapshot();
    let revision = game.revision();
    let action = Action::ChooseToken { token: DOG };
    let index = game
        .legal_actions()
        .iter()
        .position(|choice| *choice == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_view(token).card, DOG);
    game.move_object(token, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, Action::ChooseOptional { accept: false });
    settle(&mut indexed);
    assert!(indexed.controlled_token_ids(player).next().is_none());
    assert!(indexed.on_battlefield(target));
    assert_eq!(
        indexed.state.players[player.index()].cards_drawn_this_turn,
        1
    );
}
