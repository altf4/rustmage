//! Resolution-fixture coverage for cohort phasing and source-bound phase locks.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CREATURES_AND_WALKERS: u16 = 1 | 64;
const FIRESTORM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PhaseOutChosenControlled {
                kinds: CREATURES_AND_WALKERS,
                maximum: AmountValue::KickerCount,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                    kinds: CREATURES_AND_WALKERS,
                    ..BattlefieldFilter::ANY
                }]),
                predicates: &[],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(5),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                },
            },
        ],
    ),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 1,
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const NONLAND: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: true,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));

const SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: NONLAND,
            program: &[Instruction::PhaseOutTargetWhileSourceControlled],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: NONLAND,
            program: &[Instruction::PhaseOutTargetWhileSourceControlled],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SAGA_NAME: &str = "Amok Time";

const PHASE_HOLD_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[Instruction::PhaseOutTargetPlayerCreaturesUntilNextTurnEnd],
    ),
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &FIRESTORM),
        (Card::from_name(SAGA_NAME).unwrap(), &SAGA),
    ])
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn next_turn(game: &mut Game) {
    let turn = game.state.turn;
    game.state.step = Step::End;
    for _ in 0..6 {
        if game.state.turn != turn {
            return;
        }
        act(game, Action::Pass);
    }
    assert_ne!(game.state.turn, turn);
}

#[test]
fn phased_target_cohort_stays_out_until_the_resolving_players_next_turn_ends() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &PHASE_HOLD_SPELL)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    let controlled = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let gear = put(&mut game, caster, "Short Bow", Zone::Battlefield);
    let creature_ref = game.object_ref(creature);
    let gear_ref = game.object_ref(gear);
    assert!(game.attach_equipment(gear_ref, creature_ref));
    let card = spawn(&mut game, caster, spell, Zone::Hand);
    cast(&mut game, card, Some(Target::Player(opponent)));
    settle(&mut game);
    for id in [creature, second, gear] {
        assert_eq!(game.object_view(id).zone, Zone::PhasedOut);
    }
    for id in [controlled, land] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);

    let unrelated = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.phase_out_batch(&[unrelated]);
    let before_untap = game.snapshot();
    next_turn(&mut game);
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.object_view(unrelated).zone, Zone::Battlefield);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(gear).zone, Zone::PhasedOut);
    next_turn(&mut game);
    assert_eq!(game.state.active, caster);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    next_turn(&mut game);
    assert_eq!(game.state.active, opponent);
    for id in [creature, second, gear] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_ref(creature), creature_ref);
    assert_eq!(game.object_view(gear).attached_to, Some(creature_ref));

    game.restore(&before_untap).unwrap();
    next_turn(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
}

fn firestorm(game: &mut Game, player: Player, slots: u8) {
    let card = put(game, player, "Opt", Zone::Hand);
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKickerCosts { slots });
    pay(game);
    let item = game.state.stack.last().unwrap();
    assert!(item.targets.is_empty());
    assert_eq!(item.cast.unwrap().kicker_slots, Some(slots));
    pass_pair(game);
}

#[test]
fn two_independent_kicks_allow_a_simultaneous_untargeted_creature_and_walker_choice() {
    let _rules = rules();
    let player = Player::P0;
    let mut raw = scenario(player);
    let creature = put(&mut raw, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut raw, player.other(), "Hill Giant", Zone::Battlefield);
    let unprotected = put(&mut raw, player, "Hill Giant", Zone::Battlefield);
    let walker = put(
        &mut raw,
        player,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    raw.add_counter(walker, CounterKind::Loyalty, 3);
    let gear = put(&mut raw, player.other(), "Short Bow", Zone::Battlefield);
    let land = put(&mut raw, player, "Forest", Zone::Battlefield);
    let creature_ref = raw.object_ref(creature);
    let walker_ref = raw.object_ref(walker);
    let enemy_ref = raw.object_ref(enemy);
    let land_ref = raw.object_ref(land);
    let gear_ref = raw.object_ref(gear);
    assert!(raw.attach_equipment(gear_ref, creature_ref));
    raw.add_counter(creature, CounterKind::PlusOne, 1);
    firestorm(&mut raw, player, 3);

    let choice = raw.observe(player).effect_choice.unwrap();
    assert!(choice.optional);
    assert_eq!(choice.amount, 2);
    assert_eq!(choice.candidates.len(), 3);
    assert_eq!(
        raw.observe(player.other())
            .effect_choice
            .unwrap()
            .candidates,
        choice.candidates
    );
    for object in [
        land_ref,
        enemy_ref,
        gear_ref,
        ObjectRef {
            generation: creature_ref.generation + 1,
            ..creature_ref
        },
    ] {
        reject(&mut raw, Action::ChooseEffectObject { object });
    }

    let select_creature = Action::ChooseEffectObject {
        object: creature_ref,
    };
    let index = raw
        .legal_actions()
        .iter()
        .position(|a| a == &select_creature)
        .unwrap();
    let mut indexed = raw.clone();
    indexed.apply_index(player, raw.revision(), index).unwrap();
    act(&mut raw, select_creature.clone());
    assert_eq!(raw.snapshot(), indexed.snapshot());
    for id in [creature, walker, gear, enemy, unprotected] {
        assert_eq!(raw.object_view(id).zone, Zone::Battlefield);
    }
    reject(&mut raw, select_creature);
    let checkpoint = raw.snapshot();
    let select_walker = Action::ChooseEffectObject { object: walker_ref };
    act(&mut raw, select_walker.clone());
    settle(&mut raw);
    for (id, expected) in [
        (creature, Zone::PhasedOut),
        (walker, Zone::PhasedOut),
        (gear, Zone::PhasedOut),
        (enemy, Zone::Graveyard),
        (unprotected, Zone::Graveyard),
        (land, Zone::Battlefield),
    ] {
        assert_eq!(raw.object_view(id).zone, expected);
    }
    assert_eq!(raw.object_ref(creature), creature_ref);
    assert_eq!(raw.object_ref(walker), walker_ref);
    assert_eq!(raw.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(raw.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(
        raw.state.objects[gear as usize].attached_to,
        Some(creature_ref)
    );

    act(&mut indexed, Action::FinishEffectChoice);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(creature).zone, Zone::PhasedOut);
    assert_eq!(indexed.object_view(walker).zone, Zone::Graveyard);
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, select_walker);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.phase_in_for_untap(player.other());
    assert_eq!(indexed.object_view(gear).zone, Zone::PhasedOut);
    indexed.phase_in_for_untap(player);
    assert_eq!(indexed.object_view(gear).zone, Zone::Battlefield);
    assert_eq!(indexed.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(indexed.object_view(walker).zone, Zone::Battlefield);
}

#[test]
fn fewer_choices_and_zero_kicks_continue_without_an_orphan_prompt() {
    let _rules = rules();
    let player = Player::P1;
    for (slots, own) in [(0, true), (1, true), (2, false), (3, false), (3, true)] {
        let mut game = scenario(player);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let creature = own.then(|| put(&mut game, player, "Bear Cub", Zone::Battlefield));
        firestorm(&mut game, player, slots);
        let can_choose = own && slots != 0;
        if can_choose {
            assert_eq!(game.observe(player).effect_choice.unwrap().amount, 1);
            let object = game.object_ref(creature.unwrap());
            let mut skip = game.clone();
            act(&mut skip, Action::FinishEffectChoice);
            settle(&mut skip);
            assert_eq!(skip.object_view(object.card).zone, Zone::Graveyard);
            act(&mut game, Action::ChooseEffectObject { object });
        }
        settle(&mut game);
        assert!(game.observe(player).effect_choice.is_none());
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
        if let Some(id) = creature {
            assert_eq!(
                game.object_view(id).zone,
                if can_choose {
                    Zone::PhasedOut
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn chapter_phase_lock_expires_permanently_on_control_loss_or_source_phasing() {
    let _rules = rules();
    let player = Player::P1;
    let rival = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, rival, "Forest", Zone::Battlefield);
    let target = put(&mut game, rival, "Hill Giant", Zone::Battlefield);
    let gear = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let unrelated = put(&mut game, rival, "Bear Cub", Zone::Battlefield);
    let target_ref = game.object_ref(target);
    assert!(game.attach_equipment(game.object_ref(gear), target_ref));
    let saga = put(&mut game, player, SAGA_NAME, Zone::Hand);
    cast(&mut game, saga, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(2),
        },
    );
    let saga_ref = game.object_ref(saga);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(saga),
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
            target: Target::Card(target),
        },
    );
    let waiting = game.snapshot();

    let mut new_target = game.clone();
    new_target.move_object(target, Zone::Hand);
    new_target.move_object(target, Zone::Battlefield);
    assert_ne!(new_target.object_ref(target), target_ref);
    settle(&mut new_target);
    assert_eq!(new_target.object_view(target).zone, Zone::Battlefield);
    assert!(new_target.observe(rival).source_linked_effects.is_none());

    let mut missing_source = game.clone();
    missing_source.move_object(saga, Zone::Graveyard);
    settle(&mut missing_source);
    assert_eq!(missing_source.object_view(target).zone, Zone::PhasedOut);
    assert!(
        missing_source
            .observe(rival)
            .source_linked_effects
            .is_none()
    );
    missing_source.phase_in_for_untap(rival);
    assert_eq!(missing_source.object_view(target).zone, Zone::Battlefield);

    settle(&mut game);
    game.phase_out_batch(&[unrelated]);
    let locked = game.snapshot();
    let row = game.observe(rival).source_linked_effects.unwrap()[0];
    assert_eq!(row.kind, SourceLinkedEffectKind::PreventPhaseIn);
    assert_eq!(row.recipient, target_ref);
    assert_eq!(row.source, saga_ref);
    assert_eq!(row.controller, player);
    game.phase_in_for_untap(rival);
    assert_eq!(game.object_view(unrelated).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(gear).zone, Zone::PhasedOut);

    let mut phased_source = game.clone();
    phased_source.phase_out_batch(&[saga]);
    phased_source.phase_in_for_untap(player);
    assert_eq!(phased_source.object_ref(saga), saga_ref);
    assert_eq!(phased_source.object_view(saga).zone, Zone::Battlefield);
    phased_source.phase_in_for_untap(rival);
    assert_eq!(phased_source.object_view(target).zone, Zone::Battlefield);
    assert_eq!(phased_source.object_view(gear).zone, Zone::Battlefield);
    assert!(phased_source.observe(rival).source_linked_effects.is_none());

    game.change_controller(saga_ref, rival);
    game.change_controller(saga_ref, player);
    assert_eq!(game.object_ref(saga), saga_ref);
    game.phase_in_for_untap(rival);
    assert_eq!(game.object_ref(target), target_ref);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_eq!(game.object_view(gear).zone, Zone::Battlefield);
    assert!(game.observe(rival).source_linked_effects.is_none());

    game.restore(&locked).unwrap();
    game.phase_in_for_untap(rival);
    assert_eq!(game.object_view(target).zone, Zone::PhasedOut);
    game.restore(&waiting).unwrap();
    game.change_controller(saga_ref, rival);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::PhasedOut);
    assert!(game.observe(rival).source_linked_effects.is_none());
    game.phase_in_for_untap(rival);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
}
