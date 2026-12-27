//! Distributed counter costs choose exact counters on current permanents.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
use std::num::NonZeroU16;

const BASE: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemovePermanentCounters {
                    amount: NonZeroU16::new(2).unwrap(),
                    kind: CounterKind::PlusOne,
                    bearer_kinds: 16,
                },
                filter: SacrificeFilter {
                    kinds: 0,
                    source_only: false,
                    other: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        ..BASE
    }],
    ..CardRules::EMPTY
};
const MIXED_FILTERED_DRAW: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveOtherPermanentCounters {
                    amount: NonZeroU16::new(3).unwrap(),
                    bearer_kinds: 1 | 16 | 64,
                },
                filter: DRAW.activated[0].cost.additional.unwrap().filter,
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        ..BASE
    }],
    ..DRAW
};
const SINGLE_PERMANENT_COUNTER_DRAW: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveOnePermanentCounter {
                    bearer_kinds: 1 | 2 | 16 | PLANESWALKER_KIND,
                },
                filter: DRAW.activated[0].cost.additional.unwrap().filter,
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        ..BASE
    }],
    ..DRAW
};
const COLORLESS_TWO: Mana = [0, 0, 0, 0, 0, 2];
const PRODUCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS_TWO))],
        ..BASE
    }],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::PlusOne, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const PRODUCE_SHIELD: CardRules = CardRules {
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::Shield, 1)],
        ..CardExtras::EMPTY
    },
    ..PRODUCE
};

fn draw_activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn remove(object: ObjectRef) -> Action {
    remove_counter(object, CounterKind::PlusOne)
}

fn remove_counter(object: ObjectRef, counter: CounterKind) -> Action {
    Action::ChooseCreatureCounterCost { object, counter }
}

#[test]
fn one_counter_and_a_tap_cost_can_share_the_source_or_use_a_controlled_walker() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Solemn Simulacrum").unwrap(),
        &SINGLE_PERMANENT_COUNTER_DRAW,
    )]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    let enchantment = put(&mut game, player, "Omen of the Sea", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Swiftfoot Boots",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(enchantment, CounterKind::Shield, 1);
    game.add_counter(opponent, CounterKind::Shield, 1);
    reject(&mut game, draw_activation(source));

    game.add_counter(source, CounterKind::PlusOne, 1);
    game.add_counter(walker, CounterKind::Loyalty, 2);
    act(&mut game, draw_activation(source));
    for id in [enchantment, opponent] {
        let action = remove_counter(game.object_ref(id), CounterKind::Shield);
        reject(&mut game, action);
    }

    let checkpoint = game.snapshot();
    let pay_from_source = remove(game.object_ref(source));
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == pay_from_source)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, pay_from_source);
    game.apply_index(player, game.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), game.snapshot());
    if matches!(raw.state.pending, Pending::PayCosts { .. }) {
        pay(&mut raw);
    }
    assert!(raw.object_view(source).tapped);
    assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(raw.counter_count(walker, CounterKind::Loyalty), 2);
    settle(&mut raw);
    assert_eq!(raw.hand_count(player), 1);

    game.restore(&checkpoint).unwrap();
    let pay_from_walker = remove_counter(game.object_ref(walker), CounterKind::Loyalty);
    act(&mut game, pay_from_walker);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(source).tapped);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
}

#[test]
fn a_source_can_tap_before_removing_its_own_haste_counter() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Solemn Simulacrum").unwrap(),
        &SINGLE_PERMANENT_COUNTER_DRAW,
    )]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    game.state.objects[source as usize].summoning_sick = true;
    reject(&mut game, draw_activation(source));
    game.add_counter(source, CounterKind::Haste, 1);
    assert!(game.keywords(source).contains(Keywords::HASTE));

    act(&mut game, draw_activation(source));
    let payment = remove_counter(game.object_ref(source), CounterKind::Haste);
    act(&mut game, payment);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(source).tapped);
    assert!(!game.keywords(source).contains(Keywords::HASTE));
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
}

#[test]
fn repeated_and_split_selections_pay_exact_artifacts_without_targets() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Solemn Simulacrum").unwrap(), &DRAW)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    let equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let vehicle = put(&mut game, player, "Voyager Glidecar", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
    for id in [creature, enemy] {
        game.add_counter(id, CounterKind::PlusOne, 3);
    }
    game.add_counter(equipment, CounterKind::Shield, 1);
    game.add_counter(equipment, CounterKind::PlusOne, 1);
    reject(&mut game, draw_activation(source));
    game.add_counter(equipment, CounterKind::PlusOne, 1);
    game.add_counter(vehicle, CounterKind::PlusOne, 1);
    assert!(!game.is_creature(vehicle));
    act(&mut game, draw_activation(source));
    let equipment_ref = game.object_ref(equipment);
    let vehicle_ref = game.object_ref(vehicle);
    for id in [creature, enemy] {
        let object = game.object_ref(id);
        reject(&mut game, remove(object));
    }
    reject(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object: equipment_ref,
            counter: CounterKind::Shield,
        },
    );
    reject(
        &mut game,
        remove(ObjectRef {
            card: vehicle,
            generation: vehicle_ref.generation + 1,
        }),
    );
    let mut single_counter_first = game.clone();
    act(&mut game, remove(equipment_ref));
    assert_eq!(game.counter_count(equipment, CounterKind::PlusOne), 2);

    let saved = game.snapshot();
    let revision = game.revision();
    let second = remove(equipment_ref);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == second)
        .unwrap();
    assert_eq!(game.apply(opponent, second.clone()), Err(Error::WrongActor));
    assert_eq!(game.snapshot(), saved);
    let mut raw = game.clone();
    act(&mut raw, second);
    game.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), game.snapshot());
    pay(&mut raw);
    assert!(raw.state.stack[0].targets.is_empty());
    assert_eq!(raw.counter_count(equipment, CounterKind::PlusOne), 0);
    assert_eq!(raw.counter_count(equipment, CounterKind::Shield), 1);
    assert_eq!(raw.counter_count(vehicle, CounterKind::PlusOne), 1);
    settle(&mut raw);
    assert_eq!(raw.hand_count(player), 1);

    game.restore(&saved).unwrap();
    assert_eq!(
        game.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut single_counter_first, remove(vehicle_ref));
    reject(&mut single_counter_first, remove(vehicle_ref));
    act(&mut single_counter_first, remove(equipment_ref));
    pay(&mut single_counter_first);
    assert_eq!(
        single_counter_first.counter_count(vehicle, CounterKind::PlusOne),
        0
    );

    act(&mut game, remove(vehicle_ref));
    pay(&mut game);
    assert_eq!(game.counter_count(equipment, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(vehicle, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
}

#[test]
fn a_manual_mana_ability_creates_the_missing_artifact_counter_before_activation() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Solemn Simulacrum").unwrap(), &DRAW),
        (Card::from_name("Swiftfoot Boots").unwrap(), &PRODUCE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::PlusOne, 1);
    let object = game.object_ref(artifact);
    assert!(!game.is_creature(artifact));
    reject(&mut game, draw_activation(source));
    reject(&mut game, remove(object));
    // The fixed mana activation has a real additional counter-placement cost.
    let (index, mana) = game
        .legal_actions()
        .into_iter()
        .enumerate()
        .find(|(_, action)| {
            matches!(action,
                Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == artifact
            )
        })
        .expect("counter-producing mana action is reachable before payment");
    let mut raw = game.clone();
    act(&mut raw, mana);
    game.apply_index(player, game.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), game.snapshot());
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 2);
    assert!(game.object_view(artifact).tapped);
    act(&mut game, draw_activation(source));
    act(&mut game, remove(object));
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 2);
    act(&mut game, remove(object));
    pay(&mut game);
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn mixed_payment_uses_other_controlled_permanents_of_any_matching_type() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Solemn Simulacrum").unwrap(),
        &MIXED_FILTERED_DRAW,
    )]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Swiftfoot Boots",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    game.add_counter(source, CounterKind::Indestructible, 3);
    game.add_counter(enemy, CounterKind::Charge, 3);
    game.add_counter(land, CounterKind::Time, 3);
    game.add_counter(artifact, CounterKind::Charge, 1);
    game.add_counter(creature, CounterKind::PlusOne, 1);
    reject(&mut game, draw_activation(source));

    let walker = put(
        &mut game,
        player,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 2);
    game.add_counter(artifact, CounterKind::Shield, 1);
    assert!(!game.is_creature(artifact));
    assert!(!game.is_creature(walker));
    act(&mut game, draw_activation(source));
    let artifact_ref = game.object_ref(artifact);
    let creature_ref = game.object_ref(creature);
    let walker_ref = game.object_ref(walker);

    // The observer sees the ordered cost only when it can see the payer's choices.
    let observation = game.observe(player);
    let cost = observation.additional_cost.unwrap();
    assert!(matches!(
        cost.kind,
        EffectChoiceKind::RemoveOtherPermanentCounters {
            bearer_kinds: 81,
            ..
        }
    ));
    assert!(game.observe(player.other()).additional_cost.is_none());
    // Charge and shield are separate choices on the same object.
    assert!(
        observation
            .actions
            .contains(&remove_counter(artifact_ref, CounterKind::Shield))
    );
    assert!(
        observation
            .actions
            .contains(&remove_counter(artifact_ref, CounterKind::Charge))
    );
    assert_eq!(cost.candidates, [artifact_ref, creature_ref, walker_ref]);
    Game::limit_next_legality_check(0);
    let partial = game.observe(player);
    assert!(partial.manual_actions && partial.actions.is_empty());
    assert!(partial.additional_cost.unwrap().candidates.is_empty());

    for (id, kind) in [
        (source, CounterKind::Indestructible),
        (enemy, CounterKind::Charge),
        (land, CounterKind::Time),
        (artifact, CounterKind::PlusOne),
    ] {
        let object = game.object_ref(id);
        reject(&mut game, remove_counter(object, kind));
    }
    reject(
        &mut game,
        remove_counter(
            ObjectRef {
                card: artifact,
                generation: artifact_ref.generation + 1,
            },
            CounterKind::Charge,
        ),
    );

    let first = remove_counter(artifact_ref, CounterKind::Charge);
    act(&mut game, first.clone());
    reject(&mut game, first);
    act(&mut game, remove(creature_ref));
    assert_eq!(game.counter_count(artifact, CounterKind::Charge), 1);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);

    let checkpoint = game.snapshot();
    let third = remove_counter(walker_ref, CounterKind::Loyalty);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == third)
        .unwrap();
    let revision = game.revision();
    let mut raw = game.clone();
    act(&mut raw, third);
    game.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());
    pay(&mut raw);
    pay(&mut game);
    assert_eq!(game.snapshot(), raw.snapshot());
    assert!(game.state.stack[0].targets.is_empty());
    assert_eq!(game.counter_count(artifact, CounterKind::Charge), 0);
    assert_eq!(game.counter_count(artifact, CounterKind::Shield), 1);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.counter_count(source, CounterKind::Indestructible), 3);
    assert_eq!(game.counter_count(enemy, CounterKind::Charge), 3);
    assert_eq!(game.counter_count(land, CounterKind::Time), 3);

    game.restore(&checkpoint).unwrap();
    assert_eq!(
        game.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut game, remove_counter(artifact_ref, CounterKind::Shield));
    pay(&mut game);
    assert_eq!(game.counter_count(artifact, CounterKind::Shield), 0);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
}

#[test]
fn mixed_payment_uses_a_counter_kind_created_by_a_prior_mana_activation() {
    let _rules = fixture_rules::activate(&[
        (
            Card::from_name("Solemn Simulacrum").unwrap(),
            &MIXED_FILTERED_DRAW,
        ),
        (Card::from_name("Swiftfoot Boots").unwrap(), &PRODUCE_SHIELD),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::Charge, 1);
    game.add_counter(creature, CounterKind::PlusOne, 1);
    let artifact_ref = game.object_ref(artifact);
    let creature_ref = game.object_ref(creature);

    reject(&mut game, draw_activation(source));
    reject(&mut game, remove_counter(artifact_ref, CounterKind::Charge));
    choose(&mut game, |action| {
        matches!(action,
            Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == artifact
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.counter_count(artifact, CounterKind::Shield), 1);
    act(&mut game, draw_activation(source));
    act(&mut game, remove_counter(artifact_ref, CounterKind::Charge));
    act(&mut game, remove_counter(artifact_ref, CounterKind::Shield));
    act(&mut game, remove(creature_ref));
    pay(&mut game);
    assert_eq!(game.counter_count(artifact, CounterKind::Charge), 0);
    assert_eq!(game.counter_count(artifact, CounterKind::Shield), 0);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
