//! Exact physical-source returns and projected entry-face contracts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const FRONT: &str = "Brigid, Clachan's Heart";
const BACK: &str = "Brigid, Doun's Mind";

const TRANSFORM_ENTRY: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    cycling: false,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::ExileBattlefieldSourceReturn {
        transformed: true,
        under_owner: true,
    }],
    sorcery: true,
    once_per_turn: false,
};

const FRONT_RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    activated: &[TRANSFORM_ENTRY],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK_RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    entry: EntryTapped::Always,
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        program: &[Instruction::ExileBattlefieldSourceReturn {
            transformed: false,
            under_owner: false,
        }],
        sorcery: false,
        ..TRANSFORM_ENTRY
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const GRAVEYARD_RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::ReturnGraveyardSourceTransformed],
        ..TRANSFORM_ENTRY
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn face_fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name(FRONT).unwrap(), &FRONT_RULES),
        (Card::from_name(BACK).unwrap(), &BACK_RULES),
    ])
}

fn activate(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn color(value: ChoiceColor) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(value),
    }
}

#[test]
fn source_blinks_back_for_owner_and_front_again_with_owned_entry_choice() {
    let _rules = face_fixture();
    let mut parent = scenario(Player::P0);
    let card = put(&mut parent, Player::P1, FRONT, Zone::Battlefield);
    parent.state.objects[card as usize].controller = Player::P0;
    let before = parent.object_ref(card);
    parent.set_counters(card, Counters::of(CounterKind::PlusOne, 2));
    activate(&mut parent, card);
    assert!(parent.object_view(card).tapped);
    assert_eq!(parent.object_ref(card), before);
    for _ in 0..8 {
        if matches!(parent.state.pending, Pending::EntryValue { .. }) {
            break;
        }
        act(&mut parent, Action::Pass);
    }
    assert!(matches!(parent.state.pending, Pending::EntryValue { .. }));
    assert_eq!(parent.actor(), Some(Player::P1));
    let exiled = parent.object_view(card);
    assert_eq!(exiled.zone, Zone::Exile);
    assert_eq!(exiled.card, Card::from_name(FRONT).unwrap());
    assert_ne!(exiled.reference, before);
    let pending = &parent.state.entry_batch.as_ref().unwrap().moves[0];
    assert_eq!(pending.before.card, Card::from_name(BACK).unwrap());
    assert_eq!(pending.before.power, 5);
    assert!(pending.before.keywords.contains(Keywords::FLYING));

    let green = color(ChoiceColor::Green);
    let saved = parent.snapshot();
    let revision = parent.revision();
    let index = parent
        .legal_actions()
        .iter()
        .position(|action| action == &green)
        .unwrap();
    assert_eq!(
        parent.apply(Player::P0, green.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(parent.snapshot(), saved);
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    act(&mut raw, green);
    indexed.apply_index(Player::P1, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    let back = raw.object_view(card);
    assert_eq!(back.zone, Zone::Battlefield);
    assert_ne!(back.reference, exiled.reference);
    assert_eq!(back.card, Card::from_name(BACK).unwrap());
    assert_eq!(back.controller, Player::P1);
    assert!(back.tapped && back.summoning_sick);
    assert_eq!(back.counters.get(CounterKind::PlusOne), 0);
    assert_eq!(raw.state.players[1].life, 23);
    assert_eq!(raw.state.players[0].life, 20);

    raw.restore(&saved).unwrap();
    act(&mut raw, color(ChoiceColor::White));
    settle(&mut raw);
    assert_eq!(
        raw.object_view(card).entry_choice,
        Some(EntryChoiceValue::Color(ChoiceColor::White))
    );
    assert_eq!(
        indexed.object_view(card).entry_choice,
        Some(EntryChoiceValue::Color(ChoiceColor::Green))
    );
    raw.state.objects[card as usize].controller = Player::P0;
    if raw.actor() != Some(Player::P0) {
        act(&mut raw, Action::Pass);
    }
    activate(&mut raw, card);
    raw.state.objects[card as usize].controller = Player::P1;
    settle(&mut raw);
    let front = raw.object_view(card);
    assert_eq!(front.zone, Zone::Battlefield);
    assert_eq!(front.card, Card::from_name(FRONT).unwrap());
    assert_eq!(front.owner, Player::P1);
    assert_eq!(front.controller, Player::P0);
    assert_ne!(front.reference, back.reference);
    assert!(!front.tapped);
    assert!(front.entry_choice.is_none());
    assert_eq!(raw.state.players[0].life, 22);
    assert_eq!(raw.state.players[1].life, 23);
}

#[test]
fn copied_source_uses_its_physical_face_and_tokens_cannot_return() {
    let _rules = face_fixture();
    for (physical, returns) in [
        ("Grizzly Bears", false),
        ("Tony Stark", true),
        ("Sygg, Wanderwine Wisdom", true),
    ] {
        let mut g = scenario(Player::P0);
        let donor = put(&mut g, Player::P1, FRONT, Zone::Battlefield);
        let card = put(&mut g, Player::P0, physical, Zone::Battlefield);
        let reference = g.object_ref(card);
        let recipe = g.copiable_recipe(g.object_ref(donor));
        g.apply_temporary_copy(reference, recipe, CopyDeadline::EndOfTurn);
        assert_eq!(g.object_view(card).card, Card::from_name(FRONT).unwrap());
        activate(&mut g, card);
        settle(&mut g);
        let returned = g.object_view(card);
        let original = Card::from_name(physical).unwrap();
        assert_ne!(returned.reference, reference);
        assert_eq!(
            (returned.zone, returned.card),
            if returns {
                (Zone::Battlefield, original.back_face().unwrap())
            } else {
                (Zone::Exile, original)
            },
        );
        assert!(returned.temporary_copy.is_none());
        assert_eq!(g.object_view(donor).zone, Zone::Battlefield);
    }

    let mut g = scenario(Player::P0);
    let donor = put(&mut g, Player::P1, FRONT, Zone::Battlefield);
    g.stage_copy_creation(Player::P0, g.copiable_recipe(g.object_ref(donor)), 1);
    g.prepare_triggers();
    settle(&mut g);
    let token = g.state.copy_recipes.as_ref().unwrap()[0].object.card;
    g.state.objects[token as usize].summoning_sick = false;
    activate(&mut g, token);
    settle(&mut g);
    assert_eq!(g.state.objects[token as usize].zone, Zone::Outside);
}

#[test]
fn battlefield_return_requires_current_source_and_successful_exile() {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|v| v.set(None));
        }
    }
    let _rules = face_fixture();
    let _reset = Reset;
    for stale in [false, true] {
        let mut g = scenario(Player::P0);
        let card = put(&mut g, Player::P0, FRONT, Zone::Battlefield);
        activate(&mut g, card);
        if stale {
            g.move_object(card, Zone::Exile);
            g.move_object(card, Zone::Battlefield);
        } else {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|v| v.set(Some(g.object_ref(card))));
        }
        let reference = g.object_ref(card);
        settle(&mut g);
        let source = g.object_view(card);
        assert_eq!(source.reference, reference);
        assert_eq!(source.zone, Zone::Battlefield);
        assert_eq!(source.card, Card::from_name(FRONT).unwrap());
        assert_eq!(source.tapped, !stale);
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|v| v.set(None));
    }
}

#[test]
fn graveyard_activation_enters_as_a_saga_and_ignores_stale_incarnations() {
    let front = Card::from_name("Esper Origins").unwrap();
    let _rules = fixture_rules::activate(&[(front, &GRAVEYARD_RULES)]);
    for stale in [false, true] {
        let mut g = scenario(Player::P1);
        let card = put(&mut g, Player::P1, "Esper Origins", Zone::Graveyard);
        let top = g.top_library_card(Player::P1).unwrap();
        activate(&mut g, card);
        if stale {
            g.move_object(card, Zone::Exile);
            g.move_object(card, Zone::Graveyard);
        }
        let reference = g.object_ref(card);
        settle(&mut g);
        let source = g.object_view(card);
        if stale {
            assert_eq!(source.reference, reference);
            assert_eq!(source.zone, Zone::Graveyard);
            assert_eq!(source.card, front);
            assert_eq!(g.object_view(top).zone, Zone::Library);
        } else {
            assert_ne!(source.reference, reference);
            assert_eq!(source.zone, Zone::Battlefield);
            assert_eq!(source.card, front.back_face().unwrap());
            assert_eq!(source.controller, Player::P1);
            assert!(source.has_subtype("Saga"));
            assert_eq!(source.counters.get(CounterKind::Lore), 1);
            assert_eq!(source.counters.get(CounterKind::Finality), 0);
            assert_eq!(g.object_view(top).zone, Zone::Hand, "chapter I resolved");
        }
    }
}

#[test]
fn spell_return_adds_counter_only_after_actual_exile() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ExileSourceReturnTransformed {
                counter: CounterKind::Finality,
            }],
        ),
        extras: &CardExtras {
            transforming_double_face: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|v| v.set(None));
        }
    }
    let front = Card::from_name("The Enigma Jewel").unwrap();
    let _rules = fixture_rules::activate(&[(front, &RULES)]);
    let _reset = Reset;
    for redirected in [false, true] {
        let mut g = scenario(Player::P0);
        let card = put(&mut g, Player::P0, "The Enigma Jewel", Zone::Hand);
        cast(&mut g, card, None);
        let stack = g.object_ref(card);
        if redirected {
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|v| v.set(Some(stack)));
        }
        settle(&mut g);
        let source = g.object_view(card);
        assert_eq!(source.zone, Zone::Battlefield);
        assert_eq!(
            source.card,
            if redirected {
                front
            } else {
                front.back_face().unwrap()
            }
        );
        assert_eq!(
            source.counters.get(CounterKind::Finality),
            u64::from(!redirected)
        );
        assert_eq!(
            source.reference.generation,
            stack.generation + if redirected { 1 } else { 2 }
        );
        zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|v| v.set(None));
    }
}

#[test]
fn the_dying_back_face_moves_its_exact_graveyard_front_to_its_owner_bottom() {
    const DEATH: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        keywords: Keywords::FLYING,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutDeathOnLibraryBottom(TriggerObject::Source)],
        }],
        ..CardRules::EMPTY
    };
    let front = Card::from_name(FRONT).unwrap();
    let back = front.back_face().unwrap();
    let _rules = fixture_rules::activate(&[(front, &GRAVEYARD_RULES), (back, &DEATH)]);
    let owner = Player::P0;
    let controller = owner.other();
    let mut game = scenario(owner);
    let card = spawn(&mut game, owner, front, Zone::Graveyard);
    activate(&mut game, card);
    settle(&mut game);
    let permanent = game.object_ref(card);
    assert_eq!(game.object_view(card).card, back);
    game.record_control(permanent, controller, None);
    game.move_object(card, Zone::Graveyard);
    game.prepare_triggers();
    let departed = game.object_ref(card);
    assert_eq!(game.object_view(card).card, front);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.controller, controller);
    assert!(trigger.targets.is_empty());
    assert_eq!(trigger.source_move.as_ref().unwrap().after, departed);

    let top = game.object_ref(game.top_library_card(owner).unwrap());
    game.remember_private_library_top(owner, owner, top);
    let other_library = game.state.players[controller.index()].library.clone();
    let mut stale = game.clone();
    stale.move_object(card, Zone::Exile);
    stale.move_object(card, Zone::Graveyard);
    assert_ne!(stale.object_ref(card), departed);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Graveyard);

    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let payer = game.actor().unwrap();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(payer, revision, index).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[owner.index()].library[0], card);
    assert_eq!(game.object_view(card).card, front);
    assert_eq!(game.private_library_top(owner, owner), Some(top));
    assert_eq!(game.private_library_top(controller, owner), None);
    assert_eq!(
        game.state.players[controller.index()].library,
        other_library
    );
    assert!(game.observe(controller).last_target_library_move.is_none());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(payer, revision, index),
        Err(Error::StaleRevision)
    );
}

#[test]
fn a_death_return_tapped_uses_the_resolving_controller_and_the_exact_graveyard_front() {
    const DEATH: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnEventCard(
                ReturnSpec::YOUR_CONTROL.tapped(),
            )],
        }],
        ..CardRules::EMPTY
    };
    const FRONT_RETURN: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        ..GRAVEYARD_RULES
    };
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
            &[Instruction::COPY_TARGET_ABILITY],
        ),
        ..CardRules::EMPTY
    };
    let front = Card::from_name(FRONT).unwrap();
    let back = front.back_face().unwrap();
    let copier = Card::from_name("Negate").unwrap();
    let _rules =
        fixture_rules::activate(&[(front, &FRONT_RETURN), (back, &DEATH), (copier, &COPY)]);
    let owner = Player::P0;
    let controller = owner.other();
    let mut game = scenario(owner);
    let card = spawn(&mut game, owner, front, Zone::Graveyard);
    activate(&mut game, card);
    settle(&mut game);
    assert_eq!(game.object_view(card).card, back);
    game.record_control(game.object_ref(card), controller, None);
    game.move_object(card, Zone::Graveyard);
    game.prepare_triggers();
    let departed = game.object_ref(card);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.controller, controller);
    let trigger_id = trigger.id;

    let mut stale = game.clone();
    stale.move_object(card, Zone::Exile);
    stale.move_object(card, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Graveyard);

    let mut copied = game.clone();
    if copied.actor() != Some(owner) {
        act(&mut copied, Action::Pass);
    }
    let copy = spawn(&mut copied, owner, copier, Zone::Hand);
    cast(&mut copied, copy, Some(Target::Stack(trigger_id)));
    settle(&mut copied);
    settle(&mut game);
    for (branch, expected) in [(&game, controller), (&copied, owner)] {
        let returned = branch.object_view(card);
        assert_ne!(returned.reference, departed);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert_eq!(returned.card, front);
        assert_eq!(returned.owner, owner);
        assert_eq!(returned.controller, expected);
        assert!(returned.tapped);
    }
}

#[test]
fn damage_threshold_uses_settled_hits_across_control_changes_but_not_zone_changes() {
    const DEALER: CardRules = CardRules {
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::TAP,
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[
                Instruction::damage(1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceDamageDealtThisTurn,
                    minimum: 3,
                    skip: 1,
                },
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: true,
                    under_owner: true,
                },
            ],
        )],
        ..FRONT_RULES
    };
    let front = Card::from_name(FRONT).unwrap();
    let back = front.back_face().unwrap();
    let _rules = fixture_rules::activate(&[(front, &DEALER), (back, &BACK_RULES)]);
    let player = Player::P0;
    let owner = player.other();
    for (prevented, blinked, transforms) in [
        (false, false, true),
        (true, false, false),
        (false, true, false),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, owner, FRONT, Zone::Battlefield);
        let creature = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
        let walker = put(&mut game, owner, "Elspeth, Storm Slayer", Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 4);
        if prevented {
            game.add_counter(creature, CounterKind::Shield, 1);
        }
        let dealer = game.damage_source(source);
        game.apply_damage_batch(&[creature, walker].map(|card| DamageEvent {
            source: dealer,
            target: Target::Card(card),
            amount: 1,
            combat: card == creature,
            preventable: true,
        }));
        game.advance_replacements(false);
        while matches!(game.state.pending, Pending::Replacement { .. }) {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::ChooseDamageEvent { .. } | Action::ChooseReplacement { .. }
                )
            });
        }
        assert_eq!(game.object_view(creature).damage, i128::from(!prevented));
        let settled_amount = 1 + u128::from(!prevented);
        assert_eq!(
            game.damage_dealt_this_turn(dealer.reference),
            settled_amount
        );
        game.move_object(creature, Zone::Graveyard);
        if blinked {
            game.move_object(source, Zone::Exile);
            game.move_object(source, Zone::Battlefield);
        }
        let current = game.object_ref(source);
        assert_eq!(
            game.damage_dealt_this_turn(current),
            if blinked { 0 } else { settled_amount }
        );
        game.state.objects[source as usize].controller = player;
        game.state.objects[source as usize].summoning_sick = false;
        activate(&mut game, source);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(owner),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(
            matches!(game.state.pending, Pending::EntryValue { .. }),
            transforms,
            "prevented={prevented} blinked={blinked} retained amount={}",
            game.damage_dealt_this_turn(current)
        );
        if !transforms {
            settle(&mut game);
            assert_eq!(game.object_ref(source), current);
            assert_eq!(game.object_view(source).card, front);
            continue;
        }
        assert_eq!(game.actor(), Some(owner));
        let saved = game.snapshot();
        let action = color(ChoiceColor::Green);
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(owner, game.revision(), index).unwrap();
        act(&mut game, action.clone());
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let result = game.object_view(source);
        assert_eq!((result.card, result.controller), (back, owner));
        assert_ne!(result.reference, current);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn transformed_return_receipt_follows_actual_entry_and_pays_the_original_controller() {
    const RETURNER: CardRules = CardRules {
        activated: &[ActivatedAbility {
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: true,
                    under_owner: true,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::CapturedEntryResultCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
            ],
            ..TRANSFORM_ENTRY
        }],
        ..FRONT_RULES
    };
    let front = Card::from_name(FRONT).unwrap();
    let _rules = fixture_rules::activate(&[(front, &RETURNER)]);
    let caster = Player::P0;
    let owner = caster.other();
    for (blocked, returns) in [(true, false), (false, true)] {
        let mut game = scenario(caster);
        let source = put(&mut game, owner, FRONT, Zone::Battlefield);
        game.state.objects[source as usize].controller = caster;
        if blocked {
            put(&mut game, owner, "Containment Priest", Zone::Battlefield);
        }
        activate(&mut game, source);
        assert_eq!(game.controlled_token_ids(caster).count(), 0);
        let saved = game.snapshot();
        let actor = game.actor().unwrap();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(actor, game.revision(), index).unwrap();
        act(&mut game, Action::Pass);
        settle(&mut indexed);
        settle(&mut game);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let ended = game.object_view(source);
        assert_eq!(
            ended.zone,
            if returns {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert_eq!(game.controlled_token_ids(owner).count(), 0);
        let tokens: Vec<_> = game.controlled_token_ids(caster).collect();
        assert_eq!(tokens.len(), usize::from(returns));
        if let [token] = tokens.as_slice() {
            assert_eq!(ended.controller, owner);
            assert_eq!(game.object_view(*token).card, Card::from_catalogue_id(5258));
        }
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::Pass);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}
