//! Exact exile receipts, simultaneous copies and expiration at the next end step.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;
const FOOD: Card = Card::from_catalogue_id(5246);
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        // The preexisting Food subtype lets this exercise the engine independently.
        program: &[Instruction::ExileTargetAndCopyToSubtypeUntilEndStep { subtype: "Food" }],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const END_TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(7)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn token(game: &mut Game, player: Player, card: Card, tapped: bool) -> ObjectRef {
    let id = game.state.objects.len() as CardId;
    game.create_tokens(player, card, 1, tapped);
    game.object_ref(id)
}

fn view(game: &Game, id: CardId) -> ObjectView {
    game.observe(PLAYER)
        .objects
        .into_iter()
        .find(|object| object.id == id)
        .unwrap()
}

fn start_activation(game: &mut Game, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn choose_and_pay(game: &mut Game, chosen: CardId) {
    act(game, target(chosen));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn renamed(card: Card, name: &'static str) -> CopyRecipe {
    let mut recipe = CopyRecipe::new(card);
    recipe.overrides = Some(CopyOverrides {
        name: Some(name),
        ..CopyOverrides::NONE
    });
    recipe
}

#[test]
fn copies_the_frozen_cohort_and_returns_the_physical_card_to_its_owner() {
    let giant = named("Hill Giant");
    let _rules =
        fixture_rules::activate(&[(named("Bear Cub"), &COPY_ABILITY), (giant, &END_TRIGGER)]);
    let mut game = scenario(PLAYER);
    game.state.step = Step::Main2;
    let opponent = PLAYER.other();
    let source = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let target_creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let unrelated = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let legendary = put(
        &mut game,
        PLAYER,
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );
    let bounce = put(&mut game, opponent, "Unsummon", Zone::Hand);
    let first = token(&mut game, PLAYER, FOOD, true);
    let second = token(&mut game, PLAYER, FOOD, false);
    let opposing_food = token(&mut game, opponent, FOOD, false);
    let blueprint = game.object_ref(target_creature);
    game.record_control(blueprint, PLAYER, None);
    game.apply_temporary_copy(
        blueprint,
        renamed(giant, "Ancient Giant"),
        CopyDeadline::EndOfTurn,
    );
    game.add_counter(target_creature, CounterKind::PlusOne, 2);
    game.apply_temporary_copy(
        first,
        renamed(FOOD, "Pantry"),
        CopyDeadline::WhileSource { source: first },
    );
    let original_layer = view(&game, first.card)
        .temporary_copy
        .unwrap()
        .active_origin;
    assert_eq!(
        (
            view(&game, target_creature).power,
            view(&game, target_creature).toughness
        ),
        (5, 5)
    );

    start_activation(&mut game, source);
    reject(&mut game, target(unrelated));
    reject(&mut game, target(legendary));
    choose_and_pay(&mut game, target_creature);
    assert!(view(&game, source).tapped);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    cast(&mut game, bounce, Some(Target::Card(source)));
    settle(&mut game);

    let exiled = view(&game, target_creature);
    assert_eq!(exiled.zone, Zone::Exile);
    assert_ne!(exiled.reference, blueprint);
    assert_eq!(view(&game, source).zone, Zone::Hand);
    assert_eq!(view(&game, opposing_food.card).card, FOOD);
    let observation = game.observe(opponent);
    let [delayed] = &observation.delayed_returns[..] else {
        panic!("expected one delayed return");
    };
    assert_eq!(delayed.controller, PLAYER);
    assert_eq!(delayed.returning.controller, opponent);
    assert_eq!(delayed.returning.object, exiled.reference);
    for (recipient, tapped) in [(first, true), (second, false)] {
        let copy = view(&game, recipient.card);
        assert_eq!(copy.reference, recipient);
        assert_eq!(copy.name, "Ancient Giant");
        assert!(copy.is_token() && copy.is_creature() && copy.has_subtype("Giant"));
        assert!(!copy.has_subtype("Food"));
        assert_eq!((copy.power, copy.toughness), (3, 3));
        assert!(!copy.counters.has_any());
        assert_eq!(copy.tapped, tapped);
    }
    let first_copy = view(&game, first.card).temporary_copy.unwrap();
    let second_copy = view(&game, second.card).temporary_copy.unwrap();
    assert_eq!(first_copy.layers[0].origin, original_layer);
    assert_ne!(first_copy.active_origin, second_copy.active_origin);
    assert_eq!(
        first_copy.layers[1].provider_timestamp,
        second_copy.layers[0].provider_timestamp
    );
    assert_eq!(first_copy.layers[1].deadline, CopyDeadline::NextEndStep);

    let later = token(&mut game, PLAYER, FOOD, false);
    game.record_control(first, opponent, None);
    assert_eq!(view(&game, first.card).name, "Ancient Giant");
    assert_eq!(view(&game, later.card).card, FOOD);
    pass_pair(&mut game);
    let end = game.observe(PLAYER);
    assert_eq!(end.step, Step::End);
    let [returning] = &end.stack[..] else {
        panic!("copies must expire before end-step triggers are checked");
    };
    assert_eq!(returning.kind, StackKind::DelayedReturn);
    assert_eq!(view(&game, first.card).name, "Pantry");
    assert_eq!(view(&game, first.card).controller, opponent);
    assert_eq!(view(&game, second.card).card, FOOD);
    assert!(view(&game, second.card).temporary_copy.is_none());
    settle(&mut game);
    let returned = view(&game, target_creature);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.card, Card::GrizzlyBears);
    assert_eq!(returned.controller, opponent);
    assert_ne!(returned.reference, exiled.reference);
    assert!(!returned.counters.has_any());
}

#[test]
fn an_inserted_end_step_expires_copies_and_only_follows_the_original_exile_receipt() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &COPY_ABILITY)]);
    for target_is_token in [false, true] {
        let mut game = scenario(PLAYER);
        game.state.step = Step::Main2;
        let lands = [
            put(&mut game, PLAYER, "Forest", Zone::Battlefield),
            put(&mut game, PLAYER, "Forest", Zone::Battlefield),
        ];
        pass_pair(&mut game);
        game.add_end_step_if_first();
        for card in lands {
            act(&mut game, Action::TapMana { card });
        }
        let turn = game.observe(PLAYER).turn;
        let source = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
        let recipient = token(&mut game, PLAYER, FOOD, false);
        let blueprint = if target_is_token {
            token(&mut game, PLAYER, Card::DrakeToken, true)
        } else {
            let id = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
            game.object_ref(id)
        };
        game.apply_temporary_copy(
            blueprint,
            renamed(named("Hill Giant"), "Tower Giant"),
            CopyDeadline::EndOfTurn,
        );
        start_activation(&mut game, source);
        choose_and_pay(&mut game, blueprint.card);
        settle(&mut game);
        let copy = view(&game, recipient.card);
        assert_eq!(copy.name, "Tower Giant");
        assert!(!copy.tapped);
        assert_eq!(game.observe(PLAYER).delayed_returns.len(), 1);
        let exile_ref = game.observe(PLAYER).delayed_returns[0].returning.object;
        if target_is_token {
            assert!(
                !game
                    .observe(PLAYER)
                    .objects
                    .iter()
                    .any(|o| o.id == blueprint.card)
            );
        } else {
            game.move_object(blueprint.card, Zone::Exile);
            assert_ne!(view(&game, blueprint.card).reference, exile_ref);
        }

        act(&mut game, Action::Pass);
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        let revision = indexed.revision();
        indexed
            .apply_index(PLAYER.other(), revision, index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&checkpoint).unwrap();
        indexed
            .apply_index(PLAYER.other(), indexed.revision(), index)
            .unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());

        let end = game.observe(PLAYER);
        assert_eq!((end.turn, end.step), (turn, Step::End));
        assert!(end.additional_end_steps.unwrap().current_is_additional);
        assert_eq!(view(&game, recipient.card).card, FOOD);
        assert_eq!(end.stack[0].kind, StackKind::DelayedReturn);
        settle(&mut game);
        if target_is_token {
            assert!(
                !game
                    .observe(PLAYER)
                    .objects
                    .iter()
                    .any(|o| o.id == blueprint.card)
            );
        } else {
            assert_eq!(view(&game, blueprint.card).zone, Zone::Exile);
        }
    }
}

#[test]
fn a_prevented_exile_still_supplies_the_copy_with_no_object_to_return() {
    struct ResetPrevention;
    impl Drop for ResetPrevention {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &COPY_ABILITY)]);
    let mut game = scenario(PLAYER);
    game.state.step = Step::Main2;
    let source = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let recipient = token(&mut game, PLAYER, FOOD, false);
    let creature = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let exact = game.object_ref(creature);
    let bounce = put(&mut game, PLAYER.other(), "Unsummon", Zone::Hand);
    start_activation(&mut game, source);
    choose_and_pay(&mut game, creature);

    let mut illegal = game.clone();
    act(&mut illegal, Action::Pass);
    cast(&mut illegal, bounce, Some(Target::Card(creature)));
    settle(&mut illegal);
    assert_eq!(view(&illegal, recipient.card).card, FOOD);
    assert!(illegal.observe(PLAYER).delayed_returns.is_empty());

    let _reset = ResetPrevention;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(exact)));
    settle(&mut game);
    assert_eq!(view(&game, creature).reference, exact);
    assert_eq!(view(&game, creature).zone, Zone::Battlefield);
    assert_eq!(view(&game, recipient.card).card, Card::GrizzlyBears);
    pass_pair(&mut game);
    assert_eq!(view(&game, recipient.card).card, FOOD);
    assert_eq!(game.observe(PLAYER).stack[0].kind, StackKind::DelayedReturn);
    settle(&mut game);
    assert_eq!(view(&game, creature).reference, exact);
}

const ENTRANT_COPY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Dragon"])),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::CopyEnteringOnSourceUntilEndKeepingName,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn optional_copy_keeps_the_source_name_counters_and_incarnation_after_the_entrant_leaves() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &ENTRANT_COPY)]);
    let mut game = scenario(PLAYER);
    let source = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let entrant = put(&mut game, PLAYER, "Shivan Dragon", Zone::Hand);
    let reference = game.object_ref(source);
    game.add_counter(source, CounterKind::PlusOne, 1);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game.move_object(entrant, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(stats(&declined, source), (4, 4));

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_ref(source), reference);
    assert_eq!(game.object_view(source).name, "Hill Giant");
    assert!(game.object_view(source).is_legendary());
    assert!(game.keywords(source).contains(Keywords::FLYING));
    assert_eq!(stats(&game, source), (6, 6));

    game.finish_cleanup();
    assert_eq!(game.object_ref(source), reference);
    assert!(!game.object_view(source).is_legendary());
    assert_eq!(stats(&game, source), (4, 4));
}

const TOP_COPY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::RevealTopCopyCreatureOnSourceUntilEnd(Keywords::FLYING),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_top_copy_reveals_even_a_noncreature_or_after_its_source_left() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &TOP_COPY)]);
    for (top_name, remove_source, copies) in [
        ("Mountain", false, false),
        ("Bear Cub", true, false),
        ("Bear Cub", false, true),
    ] {
        let mut game = scenario(PLAYER);
        let source = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
        let top = put(&mut game, PLAYER, top_name, Zone::Library);
        game.begin_step(Step::BeginCombat);
        game.prepare_triggers();
        if remove_source {
            game.move_object(source, Zone::Graveyard);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(PLAYER.other()).zone_reveals.is_empty());
        act(&mut game, Action::ChooseOptional { accept: true });
        let public = game.observe(PLAYER.other());
        assert_eq!(public.zone_reveals.len(), 1);
        assert_eq!(public.zone_reveals[0].card, named(top_name));
        assert_eq!(game.object_view(top).zone, Zone::Library);
        if copies {
            assert_eq!(game.object_view(source).name, "Bear Cub");
            assert!(game.keywords(source).contains(Keywords::FLYING));
        } else {
            assert_eq!(game.object_view(source).name, "Hill Giant");
        }
    }
}

#[test]
fn copied_entrants_use_last_known_values_and_the_exact_hasty_cohort_exiles_next_end_step() {
    const COPY_ENTRANT: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::Enters {
                    relation: CastRelation::You,
                    other: false,
                    predicate: EntryPredicate::nontoken(CREATURE_KIND),
                },
                &[
                    Instruction::may_pay(&[ResolutionCost::mana(ManaCost::RED)], 1),
                    Instruction::CreateHastyEnteringCreatureCopyNextEndExile { ability: 1 },
                ],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::DelayedTargetEvent,
                &[Instruction::ExileDelayedBattlefieldObjects],
            ),
        ],
        ..CardRules::EMPTY
    };
    let copy_effect = named("Glorious Anthem");
    let _rules = fixture_rules::activate(&[(copy_effect, &COPY_ENTRANT)]);
    let player = PLAYER;
    let opponent = player.other();
    let mut game = scenario(player);
    game.begin_step(Step::End);
    let enchantment = put(&mut game, player, copy_effect.name(), Zone::Battlefield);
    let doubling = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let model = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let entrant = put(&mut game, player, "Snapping Sailback", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);
    let entrant_ref = game.object_ref(entrant);
    game.apply_temporary_copy(
        entrant_ref,
        game.copiable_recipe(game.object_ref(model)),
        CopyDeadline::EndOfTurn,
    );
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, bounce, Some(Target::Card(entrant)));
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
    let saved = game.snapshot();
    let action = Action::PayResolutionMana {
        payment: [0, 0, 0, 1, 0, 0],
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let mut declined = game.clone();
    declined.restore(&saved).unwrap();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.controlled_token_ids(player).count(), 0);

    let copies: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(copies.len(), 2);
    assert!(
        copies
            .iter()
            .all(|&id| game.object_view(id).name == "Hill Giant"
                && game.keywords(id).contains(Keywords::HASTE))
    );
    game.move_object(enchantment, Zone::Hand);
    game.move_object(doubling, Zone::Hand);
    game.stage_copy_creation(player, game.copiable_recipe(game.object_ref(copies[0])), 1);
    let independent = game
        .controlled_token_ids(player)
        .find(|id| !copies.contains(id))
        .unwrap();
    assert!(!game.keywords(independent).contains(Keywords::HASTE));
    game.record_control(game.object_ref(copies[0]), opponent, None);
    game.finish_cleanup();
    assert!(game.keywords(copies[0]).contains(Keywords::HASTE));
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert!(copies.iter().all(|&id| !game.on_battlefield(id)));
    assert!(game.on_battlefield(independent));
}
