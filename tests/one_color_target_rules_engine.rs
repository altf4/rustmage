//! Color-qualified targeting restrictions and independent blocking effects.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RED: u8 = 1 << ChoiceColor::Red.index();
const GREEN: u8 = 1 << ChoiceColor::Green.index();
const CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Creature));
const THRUN: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeTargetedByOpposingSourcesWithoutColor(
                ChoiceColor::Green,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
const TARGETING_ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: CREATURE,
    program: &[Instruction::Tap],
};
const ABILITY_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[TARGETING_ACTIVATION],
    ..CardRules::EMPTY
};
const SKRELV: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::ChooseColor,
            Instruction::GrantToxic {
                subject: Subject::Targets,
                amount: 1,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::GrantChosenColorHexproof(Subject::Targets),
            Instruction::CannotBeBlockedByChosenColor(Subject::Targets),
        ],
        ..TARGETING_ACTIVATION
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn paint(game: &mut Game, id: CardId, colors: u8) {
    game.set_color_effects(&[id], colors, AnimationDuration::Permanent);
}

fn pass_priority(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn spell_can_target(game: &Game, owner: Player, card: Card, target: CardId) -> bool {
    let mut proposal = game.clone();
    let spell = spawn(&mut proposal, owner, card, Zone::Hand);
    let item = proposal.cast_preview(
        owner,
        spell,
        Zone::Hand,
        proposal.object_ref(spell),
        u64::MAX,
        [0; 6],
    );
    proposal.item_target_matches(&item, TargetRule::Creature, Target::Card(target))
}

#[test]
fn opposing_nongreen_spell_restriction_survives_hexproof_suppression_and_retargeting() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &THRUN)]);
    for controller in [Player::P0, Player::P1] {
        let opponent = controller.other();
        let mut game = scenario(controller);
        let target = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
        let first = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, opponent, "Nowhere to Run", Zone::Battlefield);

        assert!(spell_can_target(&game, controller, Card::Shock, target));
        assert!(!spell_can_target(&game, opponent, Card::Shock, target));
        assert!(!spell_can_target(
            &game,
            opponent,
            named("Zuko's Exile"),
            target
        ));
        assert!(spell_can_target(
            &game,
            opponent,
            named("Giant Growth"),
            target
        ));
        assert!(spell_can_target(
            &game,
            opponent,
            named("Cactusfolk Sureshot"),
            target
        ));
        assert!(!spell_can_target(
            &game,
            opponent,
            named("Lightning Helix"),
            target
        ));

        let shock = put(&mut game, opponent, "Shock", Zone::Hand);
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: shock });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        pay(&mut game);

        let redirect = put(&mut game, controller, "Bolt Bend", Zone::Hand);
        if game.actor() == Some(opponent) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, redirect, Some(Target::Spell(shock)));
        pass_priority(&mut game);
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
        reject(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(target),
            },
        );
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(second),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    }
}

#[test]
fn opposing_ability_sources_use_current_and_last_known_colors_and_controller() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &THRUN),
        (Card::GrizzlyBears, &ABILITY_SOURCE),
    ]);
    for controller in [Player::P0, Player::P1] {
        let opponent = controller.other();
        let mut game = scenario(controller);
        let target = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let original = game.object_ref(source);

        // The ability was activated by the opponent while the source was green.
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        let legal = |game: &Game| {
            game.item_target_matches(
                &game.state.stack[0],
                TargetRule::Creature,
                Target::Card(target),
            )
        };
        assert!(legal(&game));
        paint(&mut game, source, RED | GREEN);
        assert!(legal(&game));
        paint(&mut game, source, 0);
        assert!(!legal(&game));

        // A copied ability controlled by the defender can still come from an
        // opposing source. An opposing ability can also have a friendly source.
        let mut controlled_copy = game.state.stack[0].clone();
        controlled_copy.controller = controller;
        controlled_copy.is_copy = true;
        assert!(!game.item_target_matches(
            &controlled_copy,
            TargetRule::Creature,
            Target::Card(target)
        ));
        let mut stolen = game.clone();
        stolen.record_control(original, controller, None);
        assert!(legal(&stolen));
        pass_priority(&mut stolen);
        assert!(stolen.object_view(target).tapped);

        let mut phased = game.clone();
        phased.phase_out_batch(&[source]);
        assert_eq!(phased.object_ref(source), original);
        assert!(!legal(&phased));

        game.move_object(source, Zone::Exile);
        game.move_object(source, Zone::Battlefield);
        game.record_control(game.object_ref(source), controller, None);
        paint(&mut game, source, GREEN);
        assert_ne!(game.object_ref(source), original);
        assert!(!legal(&game));
        pass_priority(&mut game);
        assert!(!game.object_view(target).tapped);
    }
}

#[test]
fn chosen_hexproof_toxic_and_blocking_are_independent_until_cleanup() {
    let skrelv = named("Solemn Simulacrum");
    let _rules = fixture_rules::activate(&[(skrelv, &SKRELV)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let red = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let mixed = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let colorless = put(&mut game, opponent, "Gingerbrute", Zone::Battlefield);
        paint(&mut game, mixed, RED | GREEN);

        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        pass_priority(&mut game);
        let choice = Action::ChooseResolutionColor {
            color: ChoiceColor::Red,
        };
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &choice)
            .unwrap();
        let checkpoint = game.snapshot();
        let mut raw = game.clone();
        act(&mut raw, choice);
        game.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        assert_eq!(game.object_view(attacker).toxic, 1);
        assert_eq!(game.object_view(attacker).colors, GREEN);
        assert!(
            game.keywords(attacker)
                .contains(Keywords::hexproof_from_color(ChoiceColor::Red))
        );
        assert!(spell_can_target(&game, player, Card::Shock, attacker));
        assert!(!spell_can_target(&game, opponent, Card::Shock, attacker));
        assert!(!spell_can_target(
            &game,
            opponent,
            named("Lightning Helix"),
            attacker
        ));
        assert!(spell_can_target(
            &game,
            opponent,
            named("Giant Growth"),
            attacker
        ));

        // Neither the color restriction nor the grant depends on Skrelv staying.
        game.move_object(source, Zone::Exile);
        let mut suppression = game.clone();
        put(
            &mut suppression,
            opponent,
            "Nowhere to Run",
            Zone::Battlefield,
        );
        assert!(spell_can_target(
            &suppression,
            opponent,
            Card::Shock,
            attacker
        ));
        assert!(!suppression.can_block_pair(red, attacker));

        let mut reentered = game.clone();
        reentered.move_object(attacker, Zone::Exile);
        reentered.move_object(attacker, Zone::Battlefield);
        assert!(reentered.can_block_pair(red, attacker));
        assert_eq!(reentered.object_view(attacker).toxic, 0);
        assert!(
            reentered
                .observe(player)
                .blocker_color_prohibitions
                .is_empty()
        );

        let mut cleaned = game.clone();
        cleaned.begin_step(Step::End);
        cleaned.give_priority();
        pass_priority(&mut cleaned);
        assert_eq!(cleaned.object_view(attacker).toxic, 0);
        assert!(
            !cleaned
                .keywords(attacker)
                .contains(Keywords::hexproof_from_color(ChoiceColor::Red))
        );
        assert!(
            cleaned
                .observe(player)
                .blocker_color_prohibitions
                .is_empty()
        );

        raw.restore(&checkpoint).unwrap();
        assert_eq!(
            raw.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(
            &mut raw,
            Action::ChooseResolutionColor {
                color: ChoiceColor::Green,
            },
        );
        assert!(raw.can_block_pair(red, attacker));
        assert!(!raw.can_block_pair(mixed, attacker));

        for _ in 0..4 {
            if matches!(game.state.pending, Pending::Attackers) {
                break;
            }
            act(&mut game, Action::Pass);
        }
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_priority(&mut game);
        let block = |blocker| Action::Block { blocker, attacker };
        reject(&mut game, block(red));
        reject(&mut game, block(mixed));
        assert!(game.legal_actions().contains(&block(colorless)));
        paint(&mut game, mixed, GREEN);
        assert!(game.legal_actions().contains(&block(mixed)));
        paint(&mut game, mixed, RED | GREEN);
        reject(&mut game, block(mixed));
        act(&mut game, block(colorless));
        act(&mut game, Action::FinishBlockers);
    }
}

const BLUE: u8 = 1 << ChoiceColor::Blue.index();
const BLACK: u8 = 1 << ChoiceColor::Black.index();
const VEIL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantControlledSpellsUncounterableThisTurn,
            Instruction::PlayerHexproofFromColorsThisTurn(&[ChoiceColor::Blue, ChoiceColor::Black]),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[],
                effect: BattlefieldGroupEffect::Grant(
                    Keywords::hexproof_from_color(ChoiceColor::Blue)
                        .union(Keywords::hexproof_from_color(ChoiceColor::Black)),
                ),
            },
        ],
    ),
    ..CardRules::EMPTY
};
const PLAYER_OR_PERMANENT: TargetRule = TargetRule::Union(&[
    TargetRule::Player {
        opponent_only: false,
    },
    TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 0,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
]);
const AIMED_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(PLAYER_OR_PERMANENT)),
        &[Instruction::damage(1)],
    ),
    ..CardRules::EMPTY
};
const DEATH_TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
const COUNTER_AND_DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::Counter, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};

fn aimed_spell_can_target(game: &Game, owner: Player, definition: Card, target: Target) -> bool {
    let mut proposal = game.clone();
    let spell = spawn(&mut proposal, owner, definition, Zone::Hand);
    let item = proposal.cast_preview(
        owner,
        spell,
        Zone::Hand,
        proposal.object_ref(spell),
        u64::MAX,
        [0; 6],
    );
    proposal.item_target_matches(&item, PLAYER_OR_PERMANENT, target)
}

#[test]
fn color_protection_uses_opposing_spell_colors_and_exact_permanent_cohort() {
    let veil = named("Giant Growth");
    let opt = named("Opt");
    let _rules = fixture_rules::activate(&[(veil, &VEIL), (opt, &AIMED_SPELL)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let creature = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let shield = spawn(&mut game, player, veil, Zone::Hand);
        cast(&mut game, shield, None);
        act(&mut game, Action::Pass);
        let before = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        indexed
            .apply_index(opponent, indexed.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&before).unwrap();
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());

        for viewer in [player, opponent] {
            let observation = game.observe(viewer);
            let protected = &observation.players[player.index()];
            assert_eq!(protected.hexproof_colors_until_end_turn, BLUE | BLACK);
            assert!(
                protected
                    .turn_cast_grants
                    .is_some_and(|grant| grant.controlled_spells_uncounterable)
            );
        }
        let late = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, late, None);
        settle(&mut game);

        for (name, blocked) in [
            ("Opt", true),
            ("Cut Down", true),
            ("Drown in the Loch", true),
            ("Shock", false),
            ("Nutrient Block", false),
        ] {
            let spell = named(name);
            for target in [
                Target::Player(player),
                Target::Card(creature),
                Target::Card(land),
            ] {
                assert_eq!(
                    aimed_spell_can_target(&game, opponent, spell, target),
                    !blocked,
                    "{player:?} {name} {target:?}"
                );
                assert!(aimed_spell_can_target(&game, player, spell, target));
            }
            assert!(aimed_spell_can_target(
                &game,
                opponent,
                spell,
                Target::Card(late)
            ));
            assert!(aimed_spell_can_target(
                &game,
                opponent,
                spell,
                Target::Card(enemy)
            ));
        }

        let blue = spawn(&mut game, opponent, opt, Zone::Hand);
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: blue });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 19);

        game.change_controller(game.object_ref(creature), opponent);
        assert!(!aimed_spell_can_target(
            &game,
            player,
            opt,
            Target::Card(creature)
        ));
        assert!(aimed_spell_can_target(
            &game,
            opponent,
            opt,
            Target::Card(creature)
        ));
        game.state.step = Step::End;
        pass_priority(&mut game);
        assert_eq!(game.state.active, opponent);
        let observation = game.observe(opponent);
        let expired = &observation.players[player.index()];
        assert_eq!(expired.hexproof_colors_until_end_turn, 0);
        assert!(expired.turn_cast_grants.is_none());
        assert!(aimed_spell_can_target(
            &game,
            opponent,
            opt,
            Target::Player(player)
        ));
        assert!(aimed_spell_can_target(
            &game,
            player,
            opt,
            Target::Card(creature)
        ));
    }
}

#[test]
fn color_protection_rechecks_trigger_targets_using_source_departure_color() {
    let veil = named("Giant Growth");
    let source = named("Goblin Piker");
    let _rules = fixture_rules::activate(&[(veil, &VEIL), (source, &DEATH_TRIGGER)]);
    let player = Player::P0;
    for (colors, expected_life) in [(BLUE, 20), (BLACK, 20), (RED, 19), (0, 19)] {
        let opponent = player.other();
        let mut game = scenario(player);
        let trigger_source = spawn(&mut game, opponent, source, Zone::Battlefield);
        paint(&mut game, trigger_source, colors);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let shield = spawn(&mut game, player, veil, Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(trigger_source)));
        pass_priority(&mut game);
        assert_eq!(game.object_view(trigger_source).zone, Zone::Graveyard);
        assert_eq!(game.object_view(trigger_source).colors, RED);
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        if matches!(game.state.pending, Pending::Targets { .. }) {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(player),
                },
            );
        }
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.controller, opponent);
        assert!(matches!(trigger.kind, StackKind::TriggeredAbility { .. }));
        assert_eq!(game.actor(), Some(player));
        cast(&mut game, shield, None);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            expected_life,
            "{colors}"
        );
    }
}

#[test]
fn color_protection_cant_counter_follows_spell_control_until_cleanup() {
    let veil = named("Giant Growth");
    let counter = named("Negate");
    let _rules = fixture_rules::activate(&[(veil, &VEIL), (counter, &COUNTER_AND_DRAW)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let older = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let shield = spawn(&mut game, player, veil, Zone::Hand);
        let counterspell = spawn(&mut game, opponent, counter, Zone::Hand);
        cast(&mut game, older, None);
        cast(&mut game, shield, None);
        assert!(game.stack_item_is_counterable(game.state.stack.last().unwrap()));
        pass_priority(&mut game);
        assert_eq!(game.state.stack.len(), 1);

        act(&mut game, Action::Pass);
        cast(&mut game, counterspell, Some(Target::Spell(older)));
        pass_priority(&mut game);
        assert_eq!(game.object_view(older).zone, Zone::Stack);
        assert_eq!(
            game.state.players[opponent.index()].cards_drawn_this_turn,
            1
        );

        let later = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, later, Some(Target::Player(opponent)));
        let original = game.state.stack.last().unwrap().clone();
        assert!(!game.stack_item_is_counterable(&original));
        let copy = game.allocate_spell_copy(&original, player);
        assert!(!game.stack_item_is_counterable(&copy));
        game.state.stack.push(copy);

        let mut stolen = game.clone();
        stolen.change_controller(stolen.object_ref(later), opponent);
        assert!(stolen.counter_stack_item(original.id, false));
        settle(&mut game);
        assert_eq!(game.object_view(older).zone, Zone::Battlefield);

        game.state.step = Step::End;
        pass_priority(&mut game);
        assert_eq!(game.state.active, opponent);
        game.state.players[player.index()].mana = [8; 6];
        act(&mut game, Action::Pass);
        let after = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, after, Some(Target::Player(opponent)));
        assert!(game.stack_item_is_counterable(game.state.stack.last().unwrap()));
    }
}

#[test]
fn a_nonempty_resolution_color_set_overwrites_and_expires() {
    const CHANGE: CardRules = CardRules {
        effect: Effect::Spell(CREATURE, &[Instruction::ChooseTargetColorsUntilEndTurn]),
        ..CardRules::EMPTY
    };
    let fixture = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &CHANGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = spawn(&mut game, player, fixture, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    pass_priority(&mut game);

    assert!(matches!(
        game.state.pending,
        Pending::ResolutionColors { .. }
    ));
    let action = |colors| Action::ChooseResolutionColors { colors };
    reject(&mut game, action(0));
    reject(&mut game, action(32));
    let menu = game.legal_actions();
    assert_eq!(
        menu.iter()
            .filter(|option| matches!(option, Action::ChooseResolutionColors { .. }))
            .count(),
        31,
    );

    let mask = (1 << ChoiceColor::White.index()) | RED;
    let selected = action(mask);
    let revision = game.revision();
    let index = menu.iter().position(|option| *option == selected).unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, selected);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(creature).colors, mask);
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, action(31));
    assert_eq!(indexed.object_view(creature).colors, 31);
    assert_eq!(game.object_view(creature).colors, mask);

    let mut new_incarnation = game.clone();
    new_incarnation.move_object(creature, Zone::Exile);
    new_incarnation.move_object(creature, Zone::Battlefield);
    assert_eq!(new_incarnation.object_view(creature).colors, GREEN);
    game.begin_step(Step::End);
    game.give_priority();
    pass_priority(&mut game);
    assert_eq!(game.object_view(creature).colors, GREEN);
}

#[test]
fn a_named_creature_pump_uses_current_control_and_copiable_names() {
    const PACK: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost::ZERO,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::Name("Grizzly Bears")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };

    let card = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(card, &PACK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Battlefield);
    let copy = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.set_copy_recipe(game.object_ref(copy), CopyRecipe::new(card));
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = spawn(&mut game, player.other(), card, Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.stats(source).power, 3);
    assert_eq!(game.stats(copy).power, 3);
    assert_eq!(game.stats(other).power, 2);
    assert_eq!(game.stats(enemy).power, 2);
    let late = spawn(&mut game, player, card, Zone::Battlefield);
    assert_eq!(game.stats(late).power, 2);
    game.begin_step(Step::End);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.stats(source).power, 2);
    assert_eq!(game.stats(copy).power, 2);
}
