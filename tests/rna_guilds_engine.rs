//! Shared guild mechanics verified through typed rules fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const ADAPT_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::Adapt(2)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const ADAPT_OVERRIDE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::GrantNextAdaptIgnoringCounters],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, card: CardId, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn adapt_is_legal_with_counters_and_checks_again_at_resolution() {
    let definition = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ADAPT_CREATURE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let creature = spawn(&mut game, player, definition, Zone::Battlefield);
        let unrelated = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(creature, CounterKind::Charge, 1);
        activate(&mut game, creature, None);
        activate(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(creature, CounterKind::Charge), 1);
        assert_eq!(game.counter_count(unrelated, CounterKind::PlusOne), 0);

        activate(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);

        activate(&mut game, creature, None);
        let original = game.object_ref(creature);
        game.move_object(creature, Zone::Exile);
        game.move_object(creature, Zone::Battlefield);
        assert_ne!(original, game.object_ref(creature));
        settle(&mut game);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 0);
    }
}

#[test]
fn adapt_override_is_public_exact_and_consumed_by_the_next_attempt() {
    let creature_definition = Card::from_name("Grizzly Bears").unwrap();
    let override_definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (creature_definition, &ADAPT_CREATURE),
        (override_definition, &ADAPT_OVERRIDE_CREATURE),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let grantor = spawn(&mut game, player, override_definition, Zone::Battlefield);
        let recipient = spawn(
            &mut game,
            player.other(),
            creature_definition,
            Zone::Battlefield,
        );
        let exact = game.object_ref(recipient);
        activate(&mut game, grantor, Some(Target::Card(recipient)));
        settle(&mut game);
        for viewer in [player, player.other()] {
            assert_eq!(game.observe(viewer).adapt_counter_overrides, [exact]);
        }

        game.move_object(grantor, Zone::Exile);
        game.record_control(exact, player, None);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let checkpoint = game.snapshot();

        // An ordinary Adapt with zero counters consumes the allowance too.
        activate(&mut game, recipient, None);
        settle(&mut game);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 4);
        assert!(game.observe(player).adapt_counter_overrides.is_empty());
        activate(&mut game, recipient, None);
        settle(&mut game);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 4);

        game.restore(&checkpoint).unwrap();
        game.add_counter(recipient, CounterKind::PlusOne, 1);
        let original_count = game.counter_count(recipient, CounterKind::PlusOne);
        let start = game.snapshot();
        let action_index = game
            .legal_actions()
            .iter()
            .position(|action| {
                matches!(action, Action::AnnounceActivate { card, ability: 0, .. } if *card == recipient)
            })
            .unwrap();
        activate(&mut game, recipient, None);
        settle(&mut game);
        let resolved = game.snapshot();
        assert_eq!(
            game.counter_count(recipient, CounterKind::PlusOne),
            original_count + 4
        );
        game.restore(&start).unwrap();
        game.apply_index(player, game.revision(), action_index)
            .unwrap();
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert!(game.snapshot() == resolved);

        game.restore(&checkpoint).unwrap();
        game.finish_cleanup();
        assert!(game.observe(player).adapt_counter_overrides.is_empty());

        game.restore(&checkpoint).unwrap();
        game.move_object(recipient, Zone::Exile);
        game.move_object(recipient, Zone::Battlefield);
        assert_ne!(game.object_ref(recipient), exact);
        assert!(game.observe(player).adapt_counter_overrides.is_empty());
    }
}

const RIOT_GRANT: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: Some(false),
        artifact: false,
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::RIOT,
};

const RIOT_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledSpellsUncounterable(1)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(0, RIOT_GRANT)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn riot_grants_each_own_nontoken_creature_one_independent_entry_choice() {
    let definition = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RIOT_PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = spawn(&mut game, player, definition, Zone::Battlefield);
        let second = spawn(&mut game, player, definition, Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let counterspell = put(&mut game, player.other(), "Counterspell", Zone::Hand);
        cast(&mut game, entrant, None);
        let reference = game.object_ref(entrant);
        act(&mut game, Action::Pass);
        cast(&mut game, counterspell, Some(Target::Spell(entrant)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(entrant).zone, Zone::Stack);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        for viewer in [player, player.other()] {
            let offer = game.observe(viewer).entry_riot.unwrap();
            assert_eq!(offer.remaining, 2);
            assert_eq!(offer.entrant, reference);
        }
        let checkpoint = game.snapshot();
        let counter = Action::ChooseEntryRiot { counter: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &counter)
            .unwrap();
        act(&mut game, counter);
        let after_counter = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == after_counter);
        act(&mut game, Action::ChooseEntryRiot { counter: false });
        assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 1);
        assert!(
            game.keywords(entrant)
                .contains(Keywords::RIOT.union(Keywords::HASTE))
        );
        assert!(!game.keywords(enemy).contains(Keywords::RIOT));

        game.record_control(game.object_ref(first), player.other(), None);
        assert!(game.keywords(enemy).contains(Keywords::RIOT));
        game.move_object(second, Zone::Exile);
        assert!(!game.keywords(entrant).contains(Keywords::RIOT));
        assert!(game.keywords(entrant).contains(Keywords::HASTE));
    }
}

#[test]
fn nontoken_riot_grant_does_not_schedule_a_large_token_batch() {
    let definition = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RIOT_PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, definition, Zone::Battlefield);
    let factory = Card::from_catalogue_id(5254);
    for _ in 0..96 {
        put(&mut game, player.other(), "Forest", Zone::Battlefield);
    }
    let group = [replacements::TokenGroupView {
        token: factory,
        amount: 32,
        tapped: false,
    }];
    assert!(!game.fixed_token_entries_required(&group));
    game.create_tokens(player, factory, 32, false);
    assert!(game.observe(player).entry_riot.is_none());
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 32);
    assert!(
        tokens
            .iter()
            .all(|&token| !game.keywords(token).contains(Keywords::RIOT))
    );
}
