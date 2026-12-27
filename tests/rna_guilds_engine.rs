//! Shared guild mechanics verified through typed rules fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules, one},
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
    activate_with_targets(game, card, 0, target.as_slice());
}

fn activate_with_targets(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &target in targets {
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

const RIOT_MANA: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::Choice {
        mask: (1 << 3) | (1 << 4),
        amount: 1,
    },
    quality: &ManaQuality {
        restriction: ManaRestriction::Unrestricted,
        spell_bonus: ManaSpellBonus::CreatureSpellRiot,
        retention: ManaRetention::Step,
    },
};

const RIOT_MANA_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(RIOT_MANA)],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn produce_riot_mana(game: &mut Game, source: CardId, production: Mana) {
    activate(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::ChooseMana { production });
    assert!(matches!(game.state.pending, Pending::Priority));
}

fn pay_green(game: &mut Game, spell: CardId) {
    act(game, Action::AnnounceCast { card: spell });
    act(
        game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
}

#[test]
fn paid_riot_mana_grants_each_instance_to_the_exact_cast_spell_and_entrant() {
    let first_definition = Card::from_name("Domri, Anarch of Bolas").unwrap();
    let second_definition = Card::from_name("Chandra, Acolyte of Flame").unwrap();
    let _rules = fixture_rules::activate(&[
        (first_definition, &RIOT_MANA_PROVIDER),
        (second_definition, &RIOT_MANA_PROVIDER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let first = spawn(&mut game, player, first_definition, Zone::Battlefield);
        let second = spawn(&mut game, player, second_definition, Zone::Battlefield);
        for source in [first, second] {
            game.add_counter(source, CounterKind::Loyalty, 3);
        }
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let plain = put(&mut game, player, "Bear Cub", Zone::Hand);
        produce_riot_mana(&mut game, first, [0, 0, 0, 1, 0, 0]);
        produce_riot_mana(&mut game, second, [0, 0, 0, 0, 1, 0]);
        game.move_object(first, Zone::Exile);
        game.move_object(second, Zone::Exile);

        act(&mut game, Action::AnnounceCast { card: creature });
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 1, 0],
            },
        );
        assert!(game.keywords(creature).contains(Keywords::RIOT));
        let spell = game.object_ref(creature);
        let effects = game.observe(player).keyword_effects;
        assert_eq!(
            effects
                .iter()
                .filter(|row| { row.recipient == spell && row.keywords.contains(Keywords::RIOT) })
                .count(),
            2
        );
        let checkpoint = game.snapshot();

        // An ordinary counterspell can stop the exact spell with the Riot grants.
        let counterspell = put(&mut game, player.other(), "Counterspell", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, counterspell, Some(Target::Spell(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert!(!game.keywords(creature).contains(Keywords::RIOT));

        game.restore(&checkpoint).unwrap();
        game.state.players[player.index()].mana = [0, 1, 0, 0, 1, 0];
        let copier = put(&mut game, player, "Double Major", Zone::Hand);
        cast(&mut game, copier, Some(Target::Spell(creature)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(player).entry_riot.is_none());
        let copied_token = game.controlled_token_ids(player).next().unwrap();
        assert!(!game.keywords(copied_token).contains(Keywords::RIOT));

        game.restore(&checkpoint).unwrap();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let offered = game.observe(player).entry_riot.unwrap();
        assert_eq!((offered.entrant, offered.remaining), (spell, 2));
        act(&mut game, Action::ChooseEntryRiot { counter: true });
        act(&mut game, Action::ChooseEntryRiot { counter: false });
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
        assert!(
            game.keywords(creature)
                .contains(Keywords::HASTE.union(Keywords::RIOT))
        );
        assert!(!game.keywords(plain).contains(Keywords::RIOT));
        game.move_object(creature, Zone::Exile);
        game.move_object(creature, Zone::Battlefield);
        assert!(!game.keywords(creature).contains(Keywords::HASTE));
        assert!(!game.keywords(creature).contains(Keywords::RIOT));
    }
}

#[test]
fn riot_mana_can_be_spent_normally_or_preserved_from_an_equal_color_payment() {
    let definition = Card::from_name("Domri, Anarch of Bolas").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RIOT_MANA_PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    let source = spawn(&mut game, player, definition, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 3);
    produce_riot_mana(&mut game, source, [0, 0, 0, 0, 1, 0]);
    let creature = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    let noncreature = put(&mut game, player, "Springleaf Drum", Zone::Hand);
    let checkpoint = game.snapshot();
    pay_green(&mut game, creature);
    assert_eq!(game.state.pending, Pending::ManaLotSpend { player });
    let payment_choice = game.snapshot();
    let spend = Action::ChooseManaLotSpend { amount: 1 };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &spend)
        .unwrap();
    act(&mut game, spend);
    let after_spending = game.snapshot();
    game.restore(&payment_choice).unwrap();
    game.apply_index(player, game.revision(), index).unwrap();
    assert!(game.snapshot() == after_spending);
    assert!(game.keywords(creature).contains(Keywords::RIOT));

    game.restore(&payment_choice).unwrap();
    act(&mut game, Action::ChooseManaLotSpend { amount: 0 });
    assert!(!game.keywords(creature).contains(Keywords::RIOT));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana[4], 1);
    pay_green(&mut game, noncreature);
    assert!(!game.keywords(noncreature).contains(Keywords::RIOT));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana[4], 0);

    game.restore(&checkpoint).unwrap();
    let other_elf = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    pay_green(&mut game, noncreature);
    act(&mut game, Action::ChooseManaLotSpend { amount: 1 });
    settle(&mut game);
    pay_green(&mut game, other_elf);
    assert!(!game.keywords(other_elf).contains(Keywords::RIOT));
    settle(&mut game);
}

const OWN_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const COUNTER_GUILDMAGE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCreatureEntryCountersThisTurn(1)],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Groups(&[
                TargetSpec::one(OWN_CREATURE),
                TargetSpec::one(TargetRule::Grouped {
                    base: &OWN_CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                }),
            ]),
            program: &[Instruction::MoveCounterBetweenTargets {
                from: 0,
                to: 1,
                kind: CounterKind::PlusOne,
            }],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn creature_entry_counter_grants_stack_for_cast_and_token_entries_until_cleanup() {
    let def = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(def, &COUNTER_GUILDMAGE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source_a = spawn(&mut game, player, def, Zone::Battlefield);
        let source_b = spawn(&mut game, player, def, Zone::Battlefield);
        let already_present = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let entrant = put(&mut game, player, "Mowu, Loyal Companion", Zone::Hand);
        for source in [source_a, source_b] {
            activate(&mut game, source, None);
            settle(&mut game);
            game.move_object(source, Zone::Exile);
        }
        for viewer in [player, player.other()] {
            assert_eq!(
                game.observe(viewer).players[player.index()].creature_entry_counters_this_turn,
                2
            );
        }
        assert_eq!(game.counter_count(already_present, CounterKind::PlusOne), 0);

        cast(&mut game, entrant, None);
        settle(&mut game);
        assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 3);

        let factory = Card::from_catalogue_id(5254);
        game.create_tokens(player, factory, 1, false);
        game.advance_replacements(false);
        game.create_tokens(player.other(), factory, 1, false);
        game.advance_replacements(false);
        let own_token = game.controlled_token_ids(player).next().unwrap();
        let enemy_token = game.controlled_token_ids(player.other()).next().unwrap();
        assert_eq!(game.counter_count(own_token, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(enemy_token, CounterKind::PlusOne), 0);
        let ordinary_artifact = put(&mut game, player, "Springleaf Drum", Zone::Hand);
        cast(&mut game, ordinary_artifact, None);
        settle(&mut game);
        assert_eq!(
            game.counter_count(ordinary_artifact, CounterKind::PlusOne),
            0
        );

        let saved = game.snapshot();
        game.finish_cleanup();
        assert_eq!(
            game.observe(player).players[player.index()].creature_entry_counters_this_turn,
            0
        );
        game.create_tokens(player, factory, 1, false);
        game.advance_replacements(false);
        let late_token = game
            .controlled_token_ids(player)
            .find(|&object| object != own_token)
            .unwrap();
        assert_eq!(game.counter_count(late_token, CounterKind::PlusOne), 0);
        game.restore(&saved).unwrap();
        assert_eq!(
            game.observe(player).players[player.index()].creature_entry_counters_this_turn,
            2
        );
    }
}

#[test]
fn moving_one_counter_requires_two_distinct_legal_targets_and_pays_before_the_award() {
    let def = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(def, &COUNTER_GUILDMAGE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, def, Zone::Battlefield);
        let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let recipient = put(
            &mut game,
            player,
            "Mowu, Loyal Companion",
            Zone::Battlefield,
        );
        game.add_counter(donor, CounterKind::PlusOne, 1);
        game.add_counter(donor, CounterKind::Charge, 1);
        let targets = [Target::Card(donor), Target::Card(recipient)];
        let start = game.snapshot();

        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        act(&mut game, Action::ChooseTarget { target: targets[0] });
        assert!(
            !game
                .legal_actions()
                .contains(&Action::ChooseTarget { target: targets[0] })
        );
        act(&mut game, Action::ChooseTarget { target: targets[1] });
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        let announced = game.snapshot();
        settle(&mut game);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(donor, CounterKind::Charge), 1);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);

        game.restore(&announced).unwrap();
        game.record_control(game.object_ref(recipient), player.other(), None);
        settle(&mut game);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 0);

        game.restore(&start).unwrap();
        put(&mut game, player.other(), "Blightbeetle", Zone::Battlefield);
        activate_with_targets(&mut game, source, 1, &targets);
        settle(&mut game);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 0);
    }
}

const UNIQUE_NAME_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NontokenCreatureEntersYouWithoutSameName,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn resolve_next(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn entry_name_trigger_uses_live_controller_owned_graveyard_and_token_names() {
    let def = Card::from_name("Glorious Anthem").unwrap();
    let bears = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(def, &UNIQUE_NAME_PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, def, Zone::Battlefield);
        put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
        let entrant = spawn(&mut game, player, bears, Zone::Hand);
        let start = game.snapshot();

        cast(&mut game, entrant, None);
        resolve_next(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

        game.restore(&start).unwrap();
        put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        cast(&mut game, entrant, None);
        resolve_next(&mut game);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

        game.restore(&start).unwrap();
        game.stage_copy_creation(player, CopyRecipe::new(bears), 1);
        game.advance_replacements(false);
        game.prepare_triggers();
        assert!(game.state.stack.is_empty());
        assert_eq!(game.controlled_token_ids(player).count(), 1);
        cast(&mut game, entrant, None);
        resolve_next(&mut game);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

        game.restore(&start).unwrap();
        let other_entrant = spawn(&mut game, player.other(), bears, Zone::Exile);
        let mut first = game.entry_move(entrant, Zone::Battlefield, false);
        let mut second = game.entry_move(other_entrant, Zone::Battlefield, false);
        first.controller = player;
        second.controller = player;
        game.stage_entries(vec![first, second], None);
        game.advance_entries();
        game.prepare_triggers();
        assert!(game.state.stack.is_empty());
        assert_eq!(game.object_view(other_entrant).controller, player);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn entry_name_trigger_rechecks_the_exact_creature_and_its_last_battlefield_name() {
    let def = Card::from_name("Glorious Anthem").unwrap();
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(def, &UNIQUE_NAME_PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = spawn(&mut game, player, def, Zone::Battlefield);
        let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let owned_giant = spawn(&mut game, player, giant, Zone::Graveyard);
        let foreign_copy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        cast(&mut game, entrant, None);
        resolve_next(&mut game);
        let exact = game.object_ref(entrant);
        assert_eq!(game.state.stack.len(), 1);
        let waiting = game.snapshot();

        game.record_control(game.object_ref(foreign_copy), player, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

        game.restore(&waiting).unwrap();
        game.move_object(entrant, Zone::Graveyard);
        assert_ne!(game.object_ref(entrant), exact);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

        game.restore(&waiting).unwrap();
        game.apply_temporary_copy(exact, CopyRecipe::new(giant), CopyDeadline::EndOfTurn);
        assert_eq!(game.object_name(entrant), "Hill Giant");
        game.move_object(entrant, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        assert_eq!(game.object_view(owned_giant).zone, Zone::Graveyard);

        game.restore(&waiting).unwrap();
        game.move_object(entrant, Zone::Exile);
        game.move_object(provider, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

        game.restore(&waiting).unwrap();
        game.move_object(entrant, Zone::Exile);
        game.move_object(entrant, Zone::Battlefield);
        assert_ne!(game.object_ref(entrant), exact);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

const COUNTER_COLLECTOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveControlledCreatureCounters(CounterKind::PlusOne),
            Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Multiple {
                    value: &AmountValue::ResolutionRemovedCounters,
                    factor: 2,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn remove_counter_amount(amount: u64) -> Action {
    Action::ChooseCounterRemoval {
        counters: Counters::of(CounterKind::PlusOne, amount),
    }
}

#[test]
fn optional_counter_removal_spans_owned_creatures_before_awarding_twice_the_actual_total() {
    let def = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(def, &COUNTER_COLLECTOR)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let large_donor = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let noncreature = put(&mut game, player, "Springleaf Drum", Zone::Battlefield);
        let receiver = spawn(&mut game, player, def, Zone::Hand);
        for (object, amount) in [
            (donor, 3),
            (large_donor, 130),
            (opposing, 4),
            (noncreature, 4),
        ] {
            game.add_counter(object, CounterKind::PlusOne, amount);
        }
        game.add_counter(donor, CounterKind::Charge, 1);
        cast(&mut game, receiver, None);
        resolve_next(&mut game);
        let triggered = game.snapshot();
        resolve_next(&mut game);
        assert_eq!(game.state.pending, Pending::TargetCounterRemoval { player });
        let choosing = game.snapshot();

        act(&mut game, Action::FinishTargetCounterRemoval);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 3);
        assert_eq!(game.counter_count(receiver, CounterKind::PlusOne), 0);

        game.restore(&choosing).unwrap();
        for ineligible in [opposing, noncreature, receiver] {
            assert!(!game.legal_actions().contains(&Action::ChooseEffectObject {
                object: game.object_ref(ineligible)
            }));
        }
        let donor_ref = game.object_ref(donor);
        let large_ref = game.object_ref(large_donor);
        act(&mut game, Action::ChooseEffectObject { object: donor_ref });
        act(&mut game, remove_counter_amount(0));
        act(&mut game, Action::ChooseEffectObject { object: donor_ref });
        let selected_donor = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == remove_counter_amount(2))
            .unwrap();
        act(&mut game, remove_counter_amount(2));
        let raw = game.snapshot();
        game.restore(&selected_donor).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        assert_eq!(
            game.observe(player)
                .distributed_counter_removal
                .unwrap()
                .selected,
            [(donor_ref, 2)]
        );
        assert!(
            game.observe(player.other())
                .distributed_counter_removal
                .is_none()
        );
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 3);
        assert!(
            !game
                .legal_actions()
                .contains(&Action::ChooseEffectObject { object: donor_ref })
        );

        act(&mut game, Action::ChooseEffectObject { object: large_ref });
        let before_invalid_amount = game.snapshot();
        assert_eq!(
            game.apply(player, remove_counter_amount(131)),
            Err(Error::IllegalAction)
        );
        assert!(game.snapshot() == before_invalid_amount);
        act(&mut game, remove_counter_amount(65));
        assert_eq!(game.counter_count(large_donor, CounterKind::PlusOne), 130);
        act(&mut game, Action::FinishTargetCounterRemoval);
        assert_eq!(game.counter_count(receiver, CounterKind::PlusOne), 134);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(donor, CounterKind::Charge), 1);
        assert_eq!(game.counter_count(large_donor, CounterKind::PlusOne), 65);
        assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 4);
        assert_eq!(game.counter_count(noncreature, CounterKind::PlusOne), 4);

        game.restore(&triggered).unwrap();
        game.move_object(receiver, Zone::Exile);
        resolve_next(&mut game);
        act(&mut game, Action::ChooseEffectObject { object: donor_ref });
        act(&mut game, remove_counter_amount(1));
        act(&mut game, Action::FinishTargetCounterRemoval);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(receiver, CounterKind::PlusOne), 0);
    }
}

#[test]
fn distributed_removal_keeps_a_bounded_ordered_menu_and_shares_owned_choices() {
    const DONORS: usize = 192;
    let def = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(def, &COUNTER_COLLECTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let donors: Vec<_> = (0..DONORS)
        .map(|_| {
            let donor = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            game.add_counter(donor, CounterKind::PlusOne, 1);
            game.object_ref(donor)
        })
        .collect();
    let receiver = spawn(&mut game, player, def, Zone::Hand);
    cast(&mut game, receiver, None);
    resolve_next(&mut game);
    resolve_next(&mut game);
    let empty_bytes = game.state_bytes();
    let choose_donor = |object| Action::ChooseEffectObject { object };
    for &object in donors.iter().step_by(2).rev() {
        act(&mut game, choose_donor(object));
        act(&mut game, remove_counter_amount(1));
    }
    let saved = game.snapshot();
    let bytes = game.state_bytes();
    assert_eq!(
        bytes - empty_bytes,
        (DONORS / 2) * std::mem::size_of::<(ObjectRef, u64)>()
    );

    Game::limit_next_legality_check(256 + 16 * DONORS);
    let menu = game.legal_action_space();
    let mut expected = vec![Action::Concede, Action::FinishTargetCounterRemoval];
    expected.extend(donors.iter().skip(1).step_by(2).copied().map(choose_donor));
    assert!(!menu.manual_actions);
    assert_eq!(menu.choices, expected);

    let rows = |branch: &Game| {
        let pending = branch
            .state
            .resolving
            .as_ref()
            .unwrap()
            .target_counter_removal
            .as_deref();
        let Some(counter_removal::TargetCounterRemoval::Distributed(choice)) = pending else {
            panic!("expected distributed selection");
        };
        choice.selected.clone()
    };
    let parent_rows = rows(&game);
    let mut raw = game.clone();
    assert!(rows(&raw).ptr_eq(&parent_rows));
    assert_eq!(raw.state_bytes(), bytes);
    let donor = *donors.last().unwrap();
    let action = choose_donor(donor);
    let index = menu.choices.iter().position(|row| *row == action).unwrap();
    act(&mut raw, action);
    act(&mut raw, remove_counter_amount(1));
    assert!(!rows(&raw).ptr_eq(&parent_rows));
    assert_eq!(rows(&game).len(), DONORS / 2);
    assert_eq!(rows(&raw).len(), DONORS / 2 + 1);
    game.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, remove_counter_amount(1));
    assert!(game.snapshot() == raw.snapshot());
    game.restore(&saved).unwrap();
    assert!(rows(&game).ptr_eq(&parent_rows));
    assert_eq!(game.state_bytes(), bytes);

    game.move_object(donor.card, Zone::Exile);
    game.move_object(donor.card, Zone::Battlefield);
    game.add_counter(donor.card, CounterKind::PlusOne, 1);
    let returned = game.object_ref(donor.card);
    assert_ne!(returned, donor);
    let stale = choose_donor(donor);
    for invalid in [
        stale,
        choose_donor(donors[0]),
        choose_donor(ObjectRef {
            card: CardId::MAX,
            generation: 0,
        }),
    ] {
        Game::limit_next_legality_check(64);
        assert_eq!(
            game.check_work(
                || game.visit_requested_actions(Some(&invalid), |action| action == invalid)
            ),
            Some(false)
        );
        reject(&mut game, invalid);
    }
    act(&mut game, choose_donor(returned));
    act(&mut game, remove_counter_amount(1));
    act(&mut game, Action::FinishTargetCounterRemoval);
    assert_eq!(
        game.counter_count(receiver, CounterKind::PlusOne),
        DONORS as u64 + 2
    );
    assert_eq!(game.counter_count(donor.card, CounterKind::PlusOne), 0);
}

const LAND_MANA_BONUS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus],
    }],
    ..CardRules::EMPTY
};

const MIXED_LAND_MANA: Mana = [0, 1, 0, 0, 0, 1];
const BLUE_BONUS: Mana = [0, 1, 0, 0, 0, 0];
const COLORLESS_BONUS: Mana = [0, 0, 0, 0, 0, 1];

const MIXED_LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(MIXED_LAND_MANA),
            quality: &ManaQuality {
                restriction: ManaRestriction::ArtifactSpell,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn each_land_mana_provider_chooses_one_actual_type_without_the_base_restriction() {
    let bonus = Card::from_name("Goblin Piker").unwrap();
    let land = Card::from_name("Evolving Wilds").unwrap();
    let _scope = fixture_rules::activate(&[(bonus, &LAND_MANA_BONUS), (land, &MIXED_LAND)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let first = spawn(&mut game, player, bonus, Zone::Battlefield);
        let second = spawn(&mut game, player, bonus, Zone::Battlefield);
        spawn(&mut game, player.other(), bonus, Zone::Battlefield);
        let land = spawn(&mut game, player, land, Zone::Battlefield);
        let land_ref = game.object_ref(land);
        let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let mut nonland = game.clone();
        choose(
            &mut nonland,
            |a| matches!(a, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == elf),
        );
        assert_eq!(
            nonland.state.players[player.index()].mana,
            [0, 0, 0, 0, 1, 0]
        );
        assert!(!nonland.mana_tap_bonus_pending());

        let tap = Action::ActivateMana {
            card: land,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: MIXED_LAND_MANA,
        };
        let mut no_bonus = game.clone();
        no_bonus.move_object(first, Zone::Exile);
        no_bonus.move_object(second, Zone::Exile);
        act(&mut no_bonus, tap.clone());
        assert_eq!(
            no_bonus.available_mana(player, mana_lots::Purpose::Other),
            [0; 6]
        );
        assert!(!no_bonus.mana_tap_bonus_pending());

        act(&mut game, tap);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        assert_eq!(
            game.observe(player).mana_tap_bonus_source,
            Some(game.object_ref(first))
        );
        reject(
            &mut game,
            Action::ChooseMana {
                production: [0, 0, 0, 0, 1, 0],
            },
        );
        let checkpoint = game.snapshot();
        let blue = Action::ChooseMana {
            production: BLUE_BONUS,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &blue)
            .unwrap();
        act(&mut game, blue);
        let raw = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        assert_eq!(
            game.observe(player).mana_tap_bonus_source,
            Some(game.object_ref(second))
        );
        act(
            &mut game,
            Action::ChooseMana {
                production: COLORLESS_BONUS,
            },
        );
        assert!(!game.mana_tap_bonus_pending());
        assert_eq!(
            game.available_mana(player, mana_lots::Purpose::Other),
            MIXED_LAND_MANA
        );
        assert!(game.mana_lots(player).iter().any(|lot| {
            lot.quality.producer == Some(land_ref)
                && lot.quality.restriction == ManaRestrictionView::ArtifactSpell
        }));
        act(&mut game, Action::AnnounceCast { card: spell });
        pay(&mut game);
        assert_eq!(
            game.available_mana(player, mana_lots::Purpose::Other),
            COLORLESS_BONUS
        );
    }
}

const SACRIFICE_OR_LIFE: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::SacrificeOrLife(5),
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 1 | 32,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
};

const SACRIFICE_OR_LIFE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(SACRIFICE_OR_LIFE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn sacrifice_or_life_additional_cost_offers_only_exact_payable_routes() {
    let select_clause = |game: &mut Game, player: Player, kind: CastCostClause| {
        let clause = game
            .observe(player)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|cost| cost.clause == kind && !cost.paid)
            .unwrap() as u16;
        act(game, Action::ChooseCastCost { clause });
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &SACRIFICE_OR_LIFE_SPELL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enchantment = put(&mut game, player, "Glorious Anthem", Zone::Battlefield);
        let artifact = put(&mut game, player, "Springleaf Drum", Zone::Battlefield);
        let hand_card = put(&mut game, player, "Bear Cub", Zone::Hand);
        let opposing = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let announce = Action::AnnounceCast { card: spell };
        let target = Action::ChooseTarget {
            target: Target::Card(opposing),
        };
        let mut blocked = game.clone();
        blocked.state.players[player.index()].life = 4;
        blocked.move_object(creature, Zone::Graveyard);
        blocked.move_object(enchantment, Zone::Graveyard);
        reject(&mut blocked, announce.clone());

        let mut low_life = game.clone();
        low_life.state.players[player.index()].life = 4;
        act(&mut low_life, announce.clone());
        act(&mut low_life, target.clone());
        act(&mut low_life, Action::BeginOrderedCosts);
        select_clause(&mut low_life, player, CastCostClause::Additional);
        reject(&mut low_life, Action::ChooseAdditionalLife);
        let sacrifice = |game: &Game, card| Action::ChooseAdditionalCost {
            object: game.object_ref(card),
        };
        let enchantment_cost = sacrifice(&low_life, enchantment);
        assert!(low_life.legal_actions().contains(&enchantment_cost));

        act(&mut game, announce);
        act(&mut game, target);
        act(&mut game, Action::BeginOrderedCosts);
        select_clause(&mut game, player, CastCostClause::Additional);
        let menu = game.legal_actions();
        assert!(menu.contains(&Action::ChooseAdditionalLife));
        assert!(menu.contains(&sacrifice(&game, creature)));
        let enchantment_cost = sacrifice(&game, enchantment);
        assert!(menu.contains(&enchantment_cost));
        for ineligible in [artifact, hand_card, opposing] {
            let candidate = sacrifice(&game, ineligible);
            reject(&mut game, candidate);
        }
        let saved = game.snapshot();
        let index = menu
            .iter()
            .position(|action| action == &enchantment_cost)
            .unwrap();
        act(&mut game, enchantment_cost);
        select_clause(&mut game, player, CastCostClause::Mana);
        pay(&mut game);
        let paid = game.snapshot();
        assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.object_view(spell).zone, Zone::Stack);
        game.restore(&saved).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        select_clause(&mut game, player, CastCostClause::Mana);
        pay(&mut game);
        assert!(game.snapshot() == paid);
        settle(&mut game);
        assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);

        game.restore(&saved).unwrap();
        act(&mut game, Action::ChooseAdditionalLife);
        select_clause(&mut game, player, CastCostClause::Mana);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 15);
        assert_eq!(game.object_view(enchantment).zone, Zone::Battlefield);
        assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    }
}

const TARGET_GREATEST_POWER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::SacrificeGreatestPowerFor(PlayerSet::Targeted),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::SacrificedPower),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn greatest_power_sacrifice_uses_the_target_players_choice_and_departure_receipt() {
    let spell = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &TARGET_GREATEST_POWER)]);
    for caster in [Player::P0, Player::P1] {
        for target in [caster, caster.other()] {
            let mut game = scenario(caster);
            let first = put(&mut game, target, "Hill Giant", Zone::Battlefield);
            let second = put(&mut game, target, "Hill Giant", Zone::Battlefield);
            let lesser = put(&mut game, target, "Bear Cub", Zone::Battlefield);
            let other = put(&mut game, target.other(), "Hill Giant", Zone::Battlefield);
            put(
                &mut game,
                target.other(),
                "Rest in Peace",
                Zone::Battlefield,
            );
            let spell = spawn(&mut game, caster, spell, Zone::Hand);
            cast(&mut game, spell, Some(Target::Player(target)));
            resolve_next(&mut game);
            assert_eq!(game.actor(), Some(target));
            let options = [first, second].map(|card| Action::Sacrifice {
                object: game.object_ref(card),
            });
            let actions = game.legal_actions();
            assert_eq!(
                actions
                    .iter()
                    .filter(|action| **action != Action::Concede)
                    .count(),
                2
            );
            assert!(actions.contains(&options[0]) && actions.contains(&options[1]));
            let checkpoint = game.snapshot();
            let index = actions
                .iter()
                .position(|action| *action == options[1])
                .unwrap();
            let mut raw = game.clone();
            act(&mut raw, options[1].clone());
            game.apply_index(target, game.revision(), index).unwrap();
            assert!(game.snapshot() == raw.snapshot());
            assert_eq!(game.object_view(second).zone, Zone::Exile);
            assert_eq!(game.state.players[caster.index()].life, 23);
            assert_eq!(game.state.players[caster.other().index()].life, 20);
            for survivor in [first, lesser, other] {
                assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
            }
            game.restore(&checkpoint).unwrap();
            act(&mut game, options[0].clone());
            assert_eq!(game.object_view(first).zone, Zone::Exile);
            assert_eq!(game.object_view(second).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn greatest_power_sacrifice_compares_signed_power_and_gains_zero_when_impossible() {
    const HIGHER: CardRules = CardRules {
        effect: Effect::Creature(-1, 3),
        ..CardRules::EMPTY
    };
    const LOWER: CardRules = CardRules {
        effect: Effect::Creature(-3, 3),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Shock").unwrap();
    let higher = Card::from_name("Grizzly Bears").unwrap();
    let lower = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (spell, &TARGET_GREATEST_POWER),
        (higher, &HIGHER),
        (lower, &LOWER),
    ]);
    let caster = Player::P0;
    let target = caster.other();
    let mut game = scenario(caster);
    let first = spawn(&mut game, target, higher, Zone::Battlefield);
    let lesser = spawn(&mut game, target, lower, Zone::Battlefield);
    let spell = spawn(&mut game, caster, spell, Zone::Hand);
    let mut protected = game.clone();
    let tamiyo = put(
        &mut protected,
        target,
        "Tamiyo, Collector of Tales",
        Zone::Battlefield,
    );
    protected.add_counter(tamiyo, CounterKind::Loyalty, 5);
    cast(&mut protected, spell, Some(Target::Player(target)));
    resolve_next(&mut protected);
    assert_eq!(protected.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(protected.object_view(first).zone, Zone::Battlefield);
    assert_eq!(protected.object_view(lesser).zone, Zone::Battlefield);
    assert_eq!(protected.state.players[caster.index()].life, 20);

    cast(&mut game, spell, Some(Target::Player(target)));
    resolve_next(&mut game);
    let expected = Action::Sacrifice {
        object: game.object_ref(first),
    };
    let menu: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|action| *action != Action::Concede)
        .collect();
    assert_eq!(menu, vec![expected.clone()]);
    act(&mut game, expected);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(lesser).zone, Zone::Battlefield);
    assert_eq!(game.state.players[caster.index()].life, 20);
}

const COUNT_PLACED_COUNTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureCounterPlaced(CounterKind::PlusOne),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::Growth,
            amount: AmountValue::CounterPlacementAmount,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn controlled_creature_counter_trigger_remembers_actual_entry_and_batch_amounts() {
    const ENTRANT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        enters: InitialCounters {
            plus_one: 3,
            ..CardRules::EMPTY.enters
        },
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Glorious Anthem").unwrap();
    let creature = Card::from_name("Grizzly Bears").unwrap();
    let _rules =
        fixture_rules::activate(&[(provider, &COUNT_PLACED_COUNTERS), (creature, &ENTRANT)]);
    for controller in [Player::P0, Player::P1] {
        let mut game = scenario(controller);
        let observer = spawn(&mut game, controller, provider, Zone::Battlefield);
        let own = spawn(&mut game, controller, creature, Zone::Hand);
        let other = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
        let opposing = put(
            &mut game,
            controller.other(),
            "Hill Giant",
            Zone::Battlefield,
        );
        let ajani = put(
            &mut game,
            controller,
            "Ajani, the Greathearted",
            Zone::Battlefield,
        );
        game.add_counter(ajani, CounterKind::Loyalty, 5);
        cast(&mut game, own, None);
        resolve_next(&mut game);
        assert_eq!(game.counter_count(own, CounterKind::PlusOne), 3);
        // A pending trigger does not sample the recipient's later counters.
        game.add_counter(own, CounterKind::PlusOne, 2);
        settle(&mut game);
        assert_eq!(game.counter_count(observer, CounterKind::Growth), 3);
        assert_eq!(game.counter_count(own, CounterKind::PlusOne), 5);
        activate_with_targets(&mut game, ajani, 1, &[]);
        resolve_next(&mut game);
        assert_eq!(game.counter_count(own, CounterKind::PlusOne), 6);
        assert_eq!(game.counter_count(other, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 0);
        for _ in 0..2 {
            if game
                .legal_actions()
                .iter()
                .any(|action| matches!(action, Action::PutTrigger { .. }))
            {
                choose(&mut game, |action| {
                    matches!(action, Action::PutTrigger { .. })
                });
            }
        }
        settle(&mut game);
        assert_eq!(game.counter_count(observer, CounterKind::Growth), 5);
    }
}

const NONMANA_LAND: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 2,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::HasNonmanaActivatedAbility,
};

const ENTRY_LAND_OR_FIGHT: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Choose no mode",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Fight another player's creature",
                    targets: one(TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1,
                        relation: 1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    }),
                    program: &[Instruction::FightSource],
                },
                SpellMode {
                    text: "Destroy a land with a nonmana activation",
                    targets: one(NONMANA_LAND),
                    program: &[Instruction::Destroy],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

const LAND_NONMANA_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledLandActivation(0)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 100,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn up_to_one_entry_mode_rechecks_printed_and_granted_nonmana_abilities_on_lands() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &ENTRY_LAND_OR_FIGHT),
        (provider, &LAND_NONMANA_GRANT),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, definition, Zone::Hand);
    let basic = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let mut no_targets = game.clone();
    let granted = put(&mut game, p, "Swamp", Zone::Battlefield);
    let printed = put(&mut game, p.other(), "Evolving Wilds", Zone::Battlefield);
    let cycling = put(&mut game, p.other(), "Zagoth Triome", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let provider = spawn(&mut game, p, provider, Zone::Battlefield);
    game.state.objects[granted as usize].tapped = true;
    for branch in [&mut game, &mut no_targets] {
        cast(branch, source, None);
        resolve_next(branch);
        assert!(
            !branch
                .legal_actions()
                .contains(&Action::ChooseMode { mode: 0 })
        );
        act(branch, Action::ChooseEntryRiot { counter: true });
        assert_eq!(branch.counter_count(source, CounterKind::PlusOne), 1);
    }
    assert!(
        no_targets
            .legal_actions()
            .contains(&Action::ChooseMode { mode: 0 })
    );
    reject(&mut no_targets, Action::ChooseMode { mode: 1 });
    reject(&mut no_targets, Action::ChooseMode { mode: 2 });
    act(&mut no_targets, Action::ChooseMode { mode: 0 });
    assert!(no_targets.state.stack.is_empty());

    let mut decline = game.clone();
    act(&mut decline, Action::ChooseMode { mode: 0 });
    assert!(decline.state.stack.is_empty());
    let mut fight = game.clone();
    act(&mut fight, Action::ChooseMode { mode: 1 });
    act(
        &mut fight,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    settle(&mut fight);
    assert_eq!(fight.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(fight.object_view(source).zone, Zone::Battlefield);

    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(basic),
        },
    );
    for id in [granted, printed, cycling] {
        assert!(game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(id)
        }));
    }
    let mut destroy = game.clone();
    act(
        &mut destroy,
        Action::ChooseTarget {
            target: Target::Card(printed),
        },
    );
    settle(&mut destroy);
    assert_eq!(destroy.object_view(printed).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(granted),
        },
    );
    game.move_object(provider, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(granted).zone, Zone::Battlefield);
}

#[test]
fn nonmana_land_targets_budget_unrelated_activation_grants_for_raw_and_indexed_play() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let activation = Card::from_name("Evolving Wilds").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ENTRY_LAND_OR_FIGHT)]);
    let player = Player::P0;
    for total in [32, 256] {
        let mut game = scenario(player);
        let mut lands = Vec::new();
        for _ in 0..total {
            lands.push(put(&mut game, player.other(), "Forest", Zone::Battlefield));
            let nonland = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            let timestamp = game.next_role_timestamp();
            game.grant_printed_activation(game.object_ref(nonland), activation, 0, timestamp);
        }
        let source = spawn(&mut game, player, definition, Zone::Hand);
        cast(&mut game, source, None);
        resolve_next(&mut game);
        act(&mut game, Action::ChooseEntryRiot { counter: false });
        // Whole-target planning includes the public target pool and one
        // layer evaluation. An extra grant scan per land exceeds the large bound.
        let budget = 2_048 + 384 * total;
        let destroy = Action::ChooseMode { mode: 2 };
        Game::limit_next_legality_check(budget);
        assert_eq!(
            game.check_work(
                || game.visit_requested_actions(Some(&destroy), |action| action == destroy)
            ),
            Some(false),
            "{total} lands and unrelated grants",
        );
        Game::limit_next_legality_check(budget);
        let no_witness = game.legal_action_space();
        assert!(!no_witness.manual_actions);
        assert_eq!(
            no_witness.choices,
            [Action::Concede, Action::ChooseMode { mode: 0 }]
        );

        let last = *lands.last().unwrap();
        let timestamp = game.next_role_timestamp();
        game.grant_printed_activation(game.object_ref(last), activation, 0, timestamp);
        act(&mut game, destroy);
        let choose = Action::ChooseTarget {
            target: Target::Card(last),
        };
        Game::limit_next_legality_check(budget);
        let witness = game.legal_action_space();
        assert!(!witness.manual_actions);
        assert_eq!(witness.choices, [Action::Concede, choose.clone()]);
        Game::limit_next_legality_check(budget);
        let rejected = Action::ChooseTarget {
            target: Target::Card(lands[0]),
        };
        assert_eq!(
            game.check_work(
                || game.visit_requested_actions(Some(&rejected), |action| action == rejected)
            ),
            Some(false)
        );
        let mut raw = game.clone();
        act(&mut raw, choose);
        Game::limit_next_legality_check(budget);
        game.apply_index(player, game.revision(), 1).unwrap();
        assert!(game.snapshot() == raw.snapshot());
        settle(&mut game);
        assert_eq!(game.object_view(last).zone, Zone::Graveyard);
    }
}

#[test]
fn land_targets_and_mana_types_share_exact_cauldron_donor_capabilities() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ENTRY_LAND_OR_FIGHT)]);
    let p = Player::P0;
    for total in [32, 192] {
        let mut game = scenario(p);
        let cauldron = put(
            &mut game,
            p.other(),
            "Agatha's Soul Cauldron",
            Zone::Battlefield,
        );
        let packet = game.activation_packet(p.other(), cauldron, 0);
        put(
            &mut game,
            p.other(),
            "Ashaya, Soul of the Wild",
            Zone::Battlefield,
        );
        let mut creatures = Vec::new();
        let mut plain = Vec::new();
        for _ in 0..total {
            let elf = put(&mut game, p.other(), "Llanowar Elves", Zone::Exile);
            game.remember_borrowed_exile(&packet, game.object_ref(elf), true);
            let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
            plain.push(land);
            let bear = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
            creatures.push(bear);
            game.add_counter(bear, CounterKind::PlusOne, 1);
        }
        game.add_counter(plain[0], CounterKind::PlusOne, 1);
        let source = spawn(&mut game, p, definition, Zone::Hand);
        cast(&mut game, source, None);
        resolve_next(&mut game);
        act(&mut game, Action::ChooseEntryRiot { counter: false });
        // Each record adds a donor, a plain land and a creature land. This
        // bound leaves room for the layer work, but not a link scan per target.
        let budget = 4_096 + 1_024 * total;
        let destroy = Action::ChooseMode { mode: 2 };
        Game::limit_next_legality_check(budget);
        assert_eq!(
            game.check_work(
                || game.visit_requested_actions(Some(&destroy), |action| action == destroy)
            ),
            Some(false),
            "{total} linked donors and land pairs",
        );
        let characterize = |game: &Game, id| {
            let query = game.characteristic_query();
            let mut recipes = Vec::new();
            query.visit_shared_mana_recipes(id, |recipe| recipes.push(recipe));
            recipes
        };
        assert_eq!(
            characterize(&game, creatures[0]),
            [ManaProduction::Fixed([0, 0, 0, 0, 1, 0])]
        );
        assert!(characterize(&game, plain[0]).is_empty());
        assert!(borrowed_activations::local_abilities(&game, creatures[0]).is_empty());

        let witness = put(&mut game, p.other(), "Unholy Officiant", Zone::Exile);
        game.remember_borrowed_exile(&packet, game.object_ref(witness), true);
        act(&mut game, destroy);
        Game::limit_next_legality_check(budget);
        let menu = game.legal_action_space();
        assert!(!menu.manual_actions);
        let mut expected = vec![Action::Concede];
        expected.extend(creatures.iter().map(|&card| Action::ChooseTarget {
            target: Target::Card(card),
        }));
        assert_eq!(menu.choices, expected);
        let mut gone = game.clone();
        gone.move_object(witness, Zone::Graveyard);
        let last = menu.choices.last().unwrap().clone();
        Game::limit_next_legality_check(budget);
        assert_eq!(
            gone.check_work(|| gone.visit_requested_actions(Some(&last), |action| action == last)),
            Some(false)
        );
        let mut raw = game.clone();
        act(&mut raw, last);
        Game::limit_next_legality_check(budget);
        game.apply_index(p, game.revision(), menu.choices.len() - 1)
            .unwrap();
        assert!(game.snapshot() == raw.snapshot());
        settle(&mut game);
        assert_eq!(
            game.object_view(*creatures.last().unwrap()).zone,
            Zone::Graveyard
        );
    }
}

const COUNTERED_COMPANY: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::OtherControlledCreaturesWithCounter(CounterKind::PlusOne),
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureCounterRule {
            kind: Some(CounterKind::PlusOne),
            keywords: Keywords::TRAMPLE,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn countered_creature_entry_guard_excludes_self_and_rechecks_another_live_creature() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COUNTERED_COMPANY)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let spell = spawn(&mut game, p, definition, Zone::Hand);
        let other = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let opposing = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        game.add_counter(opposing, CounterKind::PlusOne, 1);
        game.add_counter(other, CounterKind::Charge, 1);
        let mut self_only = game.clone();
        cast(&mut self_only, spell, None);
        settle(&mut self_only);
        assert_eq!(self_only.counter_count(spell, CounterKind::PlusOne), 1);
        assert_eq!(self_only.state.players[p.index()].cards_drawn_this_turn, 0);
        assert!(self_only.keywords(spell).contains(Keywords::TRAMPLE));
        for id in [other, opposing] {
            assert!(!self_only.keywords(id).contains(Keywords::TRAMPLE));
        }

        game.add_counter(other, CounterKind::PlusOne, 1);
        cast(&mut game, spell, None);
        resolve_next(&mut game);
        assert!(game.keywords(other).contains(Keywords::TRAMPLE));
        assert!(
            game.state
                .stack
                .last()
                .is_some_and(|item| { matches!(item.kind, StackKind::TriggeredAbility { .. }) })
        );
        let mut lost = game.clone();
        lost.move_object(other, Zone::Exile);
        settle(&mut lost);
        assert_eq!(lost.state.players[p.index()].cards_drawn_this_turn, 0);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    }
}

const TURN_HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::ControllerTurn,
                keywords: Keywords::HEXPROOF,
            },
            StaticAbilityFragment::PlayerHexproofOnYourTurn,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn own_turn_hexproof_protects_the_live_source_and_controller_from_opponents_only() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &TURN_HEXPROOF)]);
    let allowed_target = |game: &Game, target| {
        game.legal_actions()
            .contains(&Action::ChooseTarget { target })
    };
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Battlefield);
        let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let own_probe = put(&mut game, player, "Shock", Zone::Hand);
        let enemy_probe = put(&mut game, other, "Shock", Zone::Hand);
        let protected = [Target::Card(source), Target::Player(player)];
        let mut own = game.clone();
        act(&mut own, Action::AnnounceCast { card: own_probe });
        assert!(
            protected
                .into_iter()
                .all(|target| allowed_target(&own, target))
        );

        let mut attack = game.clone();
        act(&mut attack, Action::Pass);
        act(&mut attack, Action::AnnounceCast { card: enemy_probe });
        assert!(
            protected
                .into_iter()
                .all(|target| !allowed_target(&attack, target))
        );
        assert!(allowed_target(&attack, Target::Card(friendly)));
        assert!(allowed_target(&attack, Target::Player(other)));

        let mut enemy_turn = game.clone();
        enemy_turn.state.active = other;
        enemy_turn.state.priority = other;
        act(&mut enemy_turn, Action::AnnounceCast { card: enemy_probe });
        assert!(
            protected
                .into_iter()
                .all(|target| allowed_target(&enemy_turn, target))
        );

        game.change_controller(game.object_ref(source), other);
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: enemy_probe });
        assert!(
            protected
                .into_iter()
                .all(|target| allowed_target(&game, target))
        );
    }
}

const OWNED_EXILE_STAT: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Exile,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});

const SAMPLE_TARGET_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(-5),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[
            Instruction::RememberCount(AmountValue::TargetPlayerStat {
                group: 0,
                value: OWNED_EXILE_STAT,
            }),
            Instruction::DamageScaled(AmountValue::MovedCount),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
        ],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn target_relative_exile_count_uses_card_owners_and_gains_life_through_prevention() {
    let definition = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SAMPLE_TARGET_EXILE)]);
    for caster in [Player::P0, Player::P1] {
        let target = caster.other();
        let mut game = scenario(caster);
        let source = spawn(&mut game, caster, definition, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 5);
        let hidden = put(&mut game, target, "Island", Zone::Exile);
        let hidden = game.object_ref(hidden);
        game.remember_face_down_exile(hidden, 1 << target.index(), None);
        assert!(game.exiled_face_down(hidden));
        let stolen = put(&mut game, target, "Hill Giant", Zone::Battlefield);
        game.change_controller(game.object_ref(stolen), caster);
        game.move_object(stolen, Zone::Exile);
        let unrelated = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(unrelated), target);
        game.move_object(unrelated, Zone::Exile);
        let later = put(&mut game, target, "Mountain", Zone::Hand);
        activate(&mut game, source, Some(Target::Player(target)));
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        game.move_object(later, Zone::Exile);
        let mut prevent = game.clone();
        let wanderer = put(&mut prevent, target, "The Wanderer", Zone::Battlefield);
        prevent.add_counter(wanderer, CounterKind::Loyalty, 5);
        settle(&mut prevent);
        assert_eq!(prevent.state.players[caster.index()].life, 23);
        assert_eq!(prevent.state.players[target.index()].life, 20);
        settle(&mut game);
        assert_eq!(game.state.players[caster.index()].life, 23);
        assert_eq!(game.state.players[target.index()].life, 17);
    }
}
