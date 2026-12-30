use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const CONTROLLED_CREATURES_OR_WALKERS: BattlefieldFilter = BattlefieldFilter {
    kinds: 1 | PLANESWALKER_KIND,
    ..BattlefieldFilter::YOURS
};
const COPY: EntryCopySpec = EntryCopySpec {
    filters: &[CONTROLLED_CREATURES_OR_WALKERS],
    optional: true,
};
const TYPE_COUNTER_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(COPY),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithTypeCounters(&[
                TypeEntryCounter {
                    kinds: 1,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                TypeEntryCounter {
                    kinds: 64,
                    kind: CounterKind::Loyalty,
                    amount: 1,
                },
            ]),
            exceptions: CopyExceptions {
                remove_legendary: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BASIC_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(COPY),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const OWN_TURN_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: true,
    condition: None,
};
const TURN_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: true,
                kind: CounterKind::Loyalty,
                minimum: 0,
                form: SourceCreatureForm::AddCreature,
                subtypes: &["Human", "Soldier"],
                keywords: Keywords::INDESTRUCTIBLE,
            },
            StaticAbilityFragment::BaseStatSetter(OWN_TURN_BASE),
        ],
    }],
    ..CardRules::EMPTY
};
const TEMPORARY_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Human"]),
                base: Some((4, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const RETURN_FOR_COUNTER: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::ReturnControlledNonlandForCounter(
            CounterKind::PlusOne,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ENTRY_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn return_choice(object: ObjectRef) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(object),
    }
}

#[test]
fn copy_type_bonuses_sample_the_entrant_and_the_nonlegendary_exception_copies_again() {
    let _rules = fixture_rules::activate(&[
        (named("Grizzly Bears"), &TYPE_COUNTER_COPY),
        (named("Savannah Lions"), &BASIC_COPY),
        (named("Ajani, Strength of the Pride"), &TURN_WALKER),
        (named("Chandra, Awakened Inferno"), &TEMPORARY_WALKER),
    ]);
    let player = Player::P0;
    for (model_name, creature, loyalty) in [
        ("Ajani, Strength of the Pride", true, 5),
        ("Chandra, Awakened Inferno", false, 5),
        ("Bear Cub", true, 0),
    ] {
        let mut game = scenario(player);
        let model = put(&mut game, player, model_name, Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let second = put(&mut game, player, "Savannah Lions", Zone::Hand);
        if loyalty != 0 {
            game.add_counter(model, CounterKind::Loyalty, 8);
        }
        game.add_counter(model, CounterKind::PlusOne, 3);
        if model_name == "Chandra, Awakened Inferno" {
            act(
                &mut game,
                Action::AnnounceActivate {
                    card: model,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            pay(&mut game);
            settle(&mut game);
            assert_ne!(game.object_view(model).kinds & 1, 0);
        }
        cast(&mut game, first, None);
        pass_pair(&mut game);
        assert!(matches!(game.state.pending, Pending::EntryCopy { .. }));
        let foe = game.object_ref(enemy);
        reject(&mut game, Action::ChooseEntryCopy { object: Some(foe) });
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseEntryCopy { object: None });
        assert_eq!(declined.object_view(first).zone, Zone::Graveyard);

        let action = Action::ChooseEntryCopy {
            object: Some(game.object_ref(model)),
        };
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let result = game.object_view(first);
        assert_eq!(result.kinds & 1 != 0, creature);
        assert_eq!(result.counters.plus_one, u64::from(creature));
        assert_eq!(result.counters.loyalty, loyalty);
        assert!(!game.object_view(first).is_legendary());

        cast(&mut game, second, None);
        pass_pair(&mut game);
        let object = Some(game.object_ref(first));
        act(&mut game, Action::ChooseEntryCopy { object });
        let again = game.object_view(second);
        assert_eq!(again.kinds & 1 != 0, creature);
        assert_eq!(again.counters.plus_one, 0);
        assert_eq!(again.counters.loyalty, if loyalty == 0 { 0 } else { 4 });
        assert!(!game.object_view(second).is_legendary());
        assert_eq!(game.object_view(model).zone, Zone::Battlefield);
    }
}

#[test]
fn pre_entry_return_uses_owner_and_removes_the_observer_before_entry() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &RETURN_FOR_COUNTER),
        (named("Bear Cub"), &ENTRY_OBSERVER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let entrant = put(&mut game, player, "Hill Giant", Zone::Hand);
        let land = put(&mut game, player, "Island", Zone::Battlefield);
        let observer = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let old = game.object_ref(observer);
        game.record_control(old, player, None);
        cast(&mut game, entrant, None);
        pass_pair(&mut game);
        assert_eq!(game.object_view(entrant).zone, Zone::Stack);
        assert_eq!(game.object_view(observer).zone, Zone::Battlefield);
        assert_eq!(
            game.observe(player).entry_value.unwrap().kind,
            EntryChoiceKind::ReturnControlledNonlandForCounter(CounterKind::PlusOne)
        );
        for id in [land, enemy, entrant] {
            let action = return_choice(game.object_ref(id));
            reject(&mut game, action);
        }
        let before = game.snapshot();
        let action = return_choice(old);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(observer).zone, Zone::Hand);
        assert_eq!(game.object_view(observer).owner, player.other());
        assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
        assert_eq!(game.object_view(entrant).counters.plus_one, 1);
        assert!(game.state.stack.is_empty());
        indexed.restore(&before).unwrap();
        let life = indexed.state.players[player.index()].life;
        act(
            &mut indexed,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::Declined,
            },
        );
        assert_eq!(indexed.object_view(entrant).counters.plus_one, 0);
        settle(&mut indexed);
        assert_eq!(indexed.state.players[player.index()].life, life + 3);
    }
}

#[test]
fn simultaneous_entrants_cannot_pay_with_one_another_or_reuse_a_returned_object() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN_FOR_COUNTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Hill Giant", Zone::Exile);
    let second = put(&mut game, player, "Hill Giant", Zone::Exile);
    let material = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let moves = [first, second]
        .into_iter()
        .map(|id| game.entry_move(id, Zone::Battlefield, false))
        .collect();
    game.stage_entries(moves, None);
    assert!(game.advance_entries());
    let second_choice = return_choice(game.object_ref(second));
    reject(&mut game, second_choice);
    let only_payment = return_choice(game.object_ref(material));
    act(&mut game, only_payment);
    assert_eq!(game.object_view(material).zone, Zone::Hand);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.object_view(first).counters.plus_one, 1);
    assert_eq!(game.object_view(second).counters.plus_one, 0);
    assert!(matches!(game.state.pending, Pending::Priority));
}

#[test]
fn a_pre_entry_return_can_remove_the_competing_entry_exile_provider() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN_FOR_COUNTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Exile);
    let priest = put(&mut game, player, "Containment Priest", Zone::Battlefield);
    game.stage_entries(
        vec![game.entry_move(entrant, Zone::Battlefield, false)],
        None,
    );
    assert!(game.advance_entries());
    let view = game.observe(player).entry_replacement_order.unwrap();
    let intrinsic = view.effects.iter().find(|e| e.intrinsic).unwrap();
    let external = view.effects.iter().find(|e| !e.intrinsic).unwrap();
    let mut other_order = game.clone();
    act(
        &mut other_order,
        Action::ChooseEntryReplacement {
            source: external.source,
            intrinsic: false,
        },
    );
    assert_eq!(other_order.object_view(entrant).zone, Zone::Exile);
    assert_eq!(other_order.object_view(priest).zone, Zone::Battlefield);
    act(
        &mut game,
        Action::ChooseEntryReplacement {
            source: intrinsic.source,
            intrinsic: true,
        },
    );
    let choice = return_choice(game.object_ref(priest));
    act(&mut game, choice);
    assert_eq!(game.object_view(priest).zone, Zone::Hand);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.object_view(entrant).counters.plus_one, 1);
}

const ENTRY_ZOMBIE: Card = Card::from_catalogue_id(5258);
const PLANESWALKER_HISTORY_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::PlaneswalkerEnteredThisTurn,
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::create_tokens(ENTRY_ZOMBIE, 1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn a_late_end_step_observer_remembers_the_planeswalkers_actual_controller_at_entry() {
    let observer = named("Glorious Anthem");
    let _rules = fixture_rules::activate(&[(observer, &PLANESWALKER_HISTORY_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let walker = put(&mut game, player, "Narset, Parter of Veils", Zone::Hand);
        let destroyer = put(&mut game, player, "Hero's Downfall", Zone::Hand);
        let enchantment = spawn(&mut game, player, observer, Zone::Hand);
        let mut without_entry = game.clone();
        cast(&mut without_entry, enchantment, None);
        settle(&mut without_entry);
        without_entry.begin_step(Step::Main2);
        pass_pair(&mut without_entry);
        assert!(without_entry.state.stack.is_empty());

        cast(&mut game, walker, None);
        settle(&mut game);
        assert!(game.object_view(walker).kinds & PLANESWALKER_KIND != 0);
        game.change_controller(game.object_ref(walker), player.other());
        cast(&mut game, destroyer, Some(Target::Card(walker)));
        settle(&mut game);
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
        cast(&mut game, enchantment, None);
        settle(&mut game);
        game.begin_step(Step::Main2);
        let checkpoint = game.snapshot();
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::End);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].controller, player);
        settle(&mut game);
        let tokens: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(tokens.len(), 1);
        assert_eq!(game.object_view(tokens[0]).card, ENTRY_ZOMBIE);

        let resolved = game.snapshot();
        game.restore(&checkpoint).unwrap();
        pass_pair(&mut game);
        settle(&mut game);
        assert_eq!(game.snapshot(), resolved);
        game.finish_cleanup();
        game.begin_step(Step::Main2);
        pass_pair(&mut game);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.controlled_token_ids(player).count(), 1);
    }
}
