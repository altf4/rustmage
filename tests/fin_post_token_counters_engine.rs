use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensThenCounters {
            token: Card(5328),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 2,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            })),
        }],
    ),
    ..CardRules::EMPTY
};
const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::AnimateTargets(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((4, 4)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        })],
    ),
    ..CardRules::EMPTY
};

const SIZED_TOKEN: Card = Card::from_catalogue_id(5326);
const SIZED_TOKEN_RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
const SIZED_TOKEN_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: 1,
            },
            Instruction::CreateSizedTokenThenCleanup {
                token: SIZED_TOKEN,
                power: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                toughness: 1,
                cleanup: temporary_tokens::TokenCleanup::NextEndStepSacrifice,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const SIZED_TOKEN_PROHIBITION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(16)],
    }],
    ..CardRules::EMPTY
};

fn scaled_tokens(game: &Game) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.is_token() && object.zone == Zone::Battlefield && object.card == SIZED_TOKEN
        })
        .map(|(id, _)| id as CardId)
        .collect()
}

fn settle_scaled_token_replacements(game: &mut Game) {
    for _ in 0..16 {
        if game.state.stack.is_empty() && game.state.resolving.is_none() {
            return;
        }
        let replacement = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::ChooseReplacement { .. }));
        act(game, replacement.unwrap_or(Action::Pass));
    }
    panic!("scaled token replacement choices did not finish");
}

fn assert_scaled_token(game: &Game, token: CardId, power: i128) {
    assert_eq!(stats(game, token), (power, 1));
    let base = game.copiable_recipe(game.object_ref(token)).copiable_base();
    assert_eq!(
        base,
        Some(Stats {
            power,
            toughness: 1
        })
    );
    assert!(game.keywords(token).contains(Keywords::HASTE));
    assert!(game.keywords(token).contains(Keywords::TRAMPLE));
    assert!(!game.object_view(token).tapped);
    assert!(!game.state.attackers.iter().any(|row| row.card == token));
}

#[test]
fn one_scaled_token_samples_after_replacements_and_sacrifices_exact_tokens() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &SIZED_TOKEN_SOURCE),
        (SIZED_TOKEN, &SIZED_TOKEN_RULES),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
        for _ in 0..2 {
            put(&mut game, player, "Doubling Season", Zone::Battlefield);
        }
        let copying = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(source, CounterKind::Charge, 3);
        game.begin_step(Step::BeginCombat);
        game.prepare_triggers();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(scaled_tokens(&game).is_empty());
        assert_eq!(game.counter_count(source, CounterKind::Charge), 3);
        let actions = game.legal_actions();
        let index = actions
            .iter()
            .position(|action| matches!(action, Action::ChooseReplacement { .. }))
            .unwrap();
        let checkpoint = game.snapshot();
        let revision = game.revision();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, actions[index].clone());
        settle_scaled_token_replacements(&mut game);
        settle_scaled_token_replacements(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );

        assert_eq!(game.counter_count(source, CounterKind::Charge), 7);
        let tokens = scaled_tokens(&game);
        assert_eq!(tokens.len(), 4);
        for &token in &tokens {
            assert_scaled_token(&game, token, 7);
        }
        let recipe = game.copiable_recipe(game.object_ref(tokens[0]));
        game.apply_temporary_copy(game.object_ref(copying), recipe, CopyDeadline::EndOfTurn);
        assert_scaled_token(&game, copying, 7);
        game.move_object(source, Zone::Graveyard);
        game.begin_step(Step::End);
        game.prepare_triggers();
        assert_eq!(scaled_tokens(&game), tokens);
        settle(&mut game);
        assert!(scaled_tokens(&game).is_empty());
        assert_scaled_token(&game, copying, 7);
    }
}

#[test]
fn one_scaled_token_uses_departure_counters_and_creates_a_zero_power_token_if_prohibited() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &SIZED_TOKEN_SOURCE),
        (
            Card::from_name("Rest in Peace").unwrap(),
            &SIZED_TOKEN_PROHIBITION,
        ),
        (SIZED_TOKEN, &SIZED_TOKEN_RULES),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let forge = put(&mut game, player, "Short Bow", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();

    let mut departed = game.clone();
    departed.add_counter(forge, CounterKind::Charge, 4);
    departed.move_object(forge, Zone::Graveyard);
    departed.move_object(forge, Zone::Battlefield);
    departed.add_counter(forge, CounterKind::Charge, 9);
    settle(&mut departed);
    assert_eq!(departed.counter_count(forge, CounterKind::Charge), 9);
    let tokens = scaled_tokens(&departed);
    assert_eq!(tokens.len(), 1);
    assert_scaled_token(&departed, tokens[0], 4);

    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(forge, CounterKind::Charge), 0);
    let tokens = scaled_tokens(&game);
    assert_eq!(tokens.len(), 1);
    assert_scaled_token(&game, tokens[0], 0);
}

fn created(game: &Game) -> ObjectView {
    let mut tokens = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Zone::Battlefield && object.is_token())
        .map(|(id, _)| game.object_view(id as CardId));
    let token = tokens.next().unwrap();
    assert!(tokens.next().is_none());
    token
}

#[test]
fn the_live_land_count_includes_an_actual_token_land_created_by_a_replacement() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &CREATE),
        (Card::from_name("Shore Up").unwrap(), &ANIMATE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Island", Zone::Battlefield);
    put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let crown = put(&mut game, player, "Mirrormind Crown", Zone::Battlefield);
    let animate = put(&mut game, player, "Shore Up", Zone::Hand);
    cast(&mut game, animate, Some(Target::Card(forest)));
    settle(&mut game);
    assert_eq!(game.object_view(forest).kinds & 3, 3);
    choose(&mut game, |action| {
        matches!(action, Action::Activate { card, ability: 0, target: Some(Target::Card(target)), .. }
            if *card == crown && *target == forest)
    });
    settle(&mut game);
    assert_eq!(
        game.object_view(crown).attached_to,
        Some(game.object_ref(forest))
    );
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(matches!(game.state.pending, Pending::Replacement { .. }));

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    let hero = created(&declined);
    assert!(hero.card.has_subtype("Hero"));
    assert_eq!(declined.counter_count(hero.id, CounterKind::PlusOne), 2);

    let accept = Action::ChooseOptional { accept: true };
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == accept)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, accept);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    let copy = created(&game);
    assert_eq!(copy.card, Card::Forest);
    assert_eq!(copy.kinds & 3, 2);
    assert_eq!(game.counter_count(copy.id, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(forest, CounterKind::PlusOne), 0);
}
