//! Acquired nonmana instances retain immutable identity through funding previews.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const fn activation(exhaust: bool, once: bool, amount: u16) -> ActivatedAbility {
    ActivatedAbility {
        exhaust,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: if amount == 1 { ONE } else { TWO },
        sorcery: false,
        once_per_turn: once,
    }
}
const ONE: &[Instruction] = &[Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::PlusOne,
    amount: 1,
}];
const TWO: &[Instruction] = &[Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::PlusOne,
    amount: 2,
}];
const PRINTED_ONCE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[activation(false, true, 1)],
    ..CardRules::EMPTY
};
const COPIED_EXHAUST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[activation(true, false, 1)],
    ..CardRules::EMPTY
};
const GRANTED_ONCE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        ..activation(false, true, 2)
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const GRANTED_EXHAUST: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        ..activation(true, false, 2)
    }],
    ..GRANTED_ONCE
};
fn acquire(g: &mut Game, source: CardId) -> Action {
    let timestamp = g.next_role_timestamp();
    let source = g.object_ref(source);
    g.grant_recipient_ability(
        source,
        Card::LlanowarElves,
        SelfGrantedAbilityKind::Activated { ability: 0 },
        timestamp,
        None,
    );
    Action::AnnounceSelfGrantedAbility {
        source,
        grant_timestamp: timestamp,
        counter_payment: Counters::default(),
    }
}
fn use_printed(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
    settle(g);
}
fn use_acquired(g: &mut Game, action: Action) {
    act(g, action);
    pay(g);
    settle(g);
}

#[test]
fn a_chapter_gives_only_its_current_creature_group_the_exact_temporary_activation() {
    const FIGHT: ActivatedAbility = ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::FightSource],
        ..activation(false, false, 1)
    };
    const CHAPTER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrantControlledCreatureActivationUntilEndOfTurn(1),
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: true,
                    under_owner: true,
                },
            ],
        }],
        activated: &[activation(false, false, 2), FIGHT],
        extras: &CardExtras {
            self_granted_activation_templates: &[0, 1],
            transforming_double_face: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const RETURNED: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        ..CardRules::EMPTY
    };
    const REMOVE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
        ),
        ..CardRules::EMPTY
    };
    let saga_name = "The Legend of Roku // Avatar Roku";
    let saga_def = Card::from_name(saga_name).unwrap();
    let returned = Card::from_name("Avatar Roku").unwrap();
    let _scope = fixture_rules::activate(&[
        (saga_def, &CHAPTER),
        (returned, &RETURNED),
        (Card::from_name("Opt").unwrap(), &REMOVE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let saga = put(&mut game, player, saga_name, Zone::Battlefield);
    let fighter = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let saga_ref = game.object_ref(saga);
    let fighter_ref = game.object_ref(fighter);
    let ally_ref = game.object_ref(ally);
    game.change_controller(ally_ref, player);
    game.add_counter(saga, CounterKind::Lore, 2);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().object, saga_ref);
    assert!(game.state.stack[0].targets.is_empty());

    let mut absent = game.clone();
    absent.move_object(saga, Zone::Exile);
    settle(&mut absent);
    assert_eq!(absent.object_view(saga).zone, Zone::Exile);
    assert_eq!(
        absent.observe(player).self_granted_abilities.unwrap().len(),
        2
    );

    settle(&mut game);
    assert_ne!(game.object_ref(saga), saga_ref);
    assert_eq!(game.object_view(saga).card, returned);
    let rows = game.observe(player).self_granted_abilities.unwrap();
    assert_eq!(
        rows.iter().map(|row| row.recipient).collect::<Vec<_>>(),
        [fighter_ref, ally_ref]
    );
    let stamp = rows[0].timestamp;
    for row in rows {
        assert_eq!(row.timestamp, stamp);
        assert_eq!(row.granting_card, saga_def);
        assert_eq!(row.kind, SelfGrantedAbilityKind::Activated { ability: 1 });
        assert_eq!(row.expires_turn, Some(game.state.turn));
    }
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let grant_action = |source| Action::AnnounceSelfGrantedAbility {
        source,
        grant_timestamp: stamp,
        counter_payment: Counters::default(),
    };
    assert!(
        !game
            .legal_actions()
            .contains(&grant_action(game.object_ref(late)))
    );
    assert!(
        !game
            .legal_actions()
            .contains(&grant_action(game.object_ref(saga)))
    );

    let mut suppressed = game.clone();
    let spell = put(&mut suppressed, player, "Opt", Zone::Hand);
    cast(&mut suppressed, spell, Some(Target::Card(fighter)));
    settle(&mut suppressed);
    reject(&mut suppressed, grant_action(fighter_ref));
    assert!(suppressed.legal_actions().contains(&grant_action(ally_ref)));

    let mut returned_ally = game.clone();
    returned_ally.move_object(ally, Zone::Exile);
    returned_ally.move_object(ally, Zone::Battlefield);
    assert!(
        returned_ally
            .observe(player)
            .self_granted_abilities
            .unwrap()
            .iter()
            .all(|row| row.recipient != ally_ref)
    );

    game.change_controller(fighter_ref, opponent);
    reject(&mut game, grant_action(fighter_ref));
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    let action = grant_action(fighter_ref);
    let index = game
        .legal_actions()
        .iter()
        .position(|row| *row == action)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.observe(opponent).targeting_group, Some(0));
    assert_eq!(game.observe(player).targeting_group, None);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut game, target(other));
    act(&mut game, target(ally));
    let before = game.state.players[opponent.index()]
        .mana
        .iter()
        .sum::<u32>();
    pay(&mut game);
    assert_eq!(
        game.state.players[opponent.index()]
            .mana
            .iter()
            .sum::<u32>(),
        before - 1
    );
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(game.object_view(fighter).damage, 2);

    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(opponent).self_granted_abilities.is_none());
}

#[test]
fn temporary_target_activation_keeps_the_donor_slot_and_uses_the_recipients_controller() {
    const DONOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[
            ActivatedAbility {
                cost: ActivationCost {
                    generic: 1,
                    mana_component: true,
                    ..ActivationCost::ZERO
                },
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
                program: &[
                    Instruction::PutCounters {
                        subject: Subject::Targets,
                        kind: CounterKind::Charge,
                        amount: 1,
                    },
                    Instruction::IfSubject {
                        subject: Subject::Targets,
                        filter: CreatureFilter {
                            relation: -1,
                            other: true,
                            subtype: None,
                            keyword: Keywords::NONE,
                            attacking: false,
                            tokens: None,
                            artifact: false,
                        },
                        skip: 1,
                    },
                    Instruction::GrantTargetActivationUntilEndOfTurn(1),
                ],
                ..activation(false, false, 1)
            },
            ActivatedAbility {
                cost: ActivationCost {
                    generic: 2,
                    mana_component: true,
                    ..ActivationCost::ZERO
                },
                ..activation(false, false, 2)
            },
        ],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DONOR)]);
    let mut parent = scenario(Player::P0);
    let donor = put(&mut parent, Player::P0, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut parent, Player::P1, "Goblin Piker", Zone::Battlefield);
    let recipient = parent.object_ref(target);
    for choice in [donor, target] {
        act(
            &mut parent,
            Action::AnnounceActivate {
                card: donor,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut parent,
            Action::ChooseTarget {
                target: Target::Card(choice),
            },
        );
        pay(&mut parent);
        settle(&mut parent);
        assert_eq!(parent.counter_count(choice, CounterKind::Charge), 1);
        if choice == donor {
            assert!(parent.observe(Player::P0).self_granted_abilities.is_none());
        }
    }

    let grants = parent.observe(Player::P0).self_granted_abilities.unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].recipient, recipient);
    assert_eq!(grants[0].granting_card, Card::GrizzlyBears);
    assert_eq!(grants[0].expires_turn, Some(parent.state.turn));
    let action = Action::AnnounceSelfGrantedAbility {
        source: recipient,
        grant_timestamp: grants[0].timestamp,
        counter_payment: Counters::default(),
    };
    reject(&mut parent, action.clone());
    act(
        &mut parent,
        Action::AnnounceActivate {
            card: donor,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut parent);
    settle(&mut parent);
    assert_eq!(parent.counter_count(donor, CounterKind::PlusOne), 2);
    assert_eq!(parent.counter_count(target, CounterKind::PlusOne), 0);

    act(&mut parent, Action::Pass);
    assert_eq!(parent.actor(), Some(Player::P1));
    let index = parent
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let revision = parent.revision();
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent;
    use_acquired(&mut raw, action.clone());
    indexed.apply_index(Player::P1, revision, index).unwrap();
    pay(&mut indexed);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.counter_count(target, CounterKind::PlusOne), 2);
    assert_eq!(raw.counter_count(donor, CounterKind::PlusOne), 2);
    assert_eq!(raw.state.players[0].mana.iter().sum::<u32>(), 44);
    assert_eq!(raw.state.players[1].mana.iter().sum::<u32>(), 46);

    indexed.restore(&saved).unwrap();
    use_acquired(&mut indexed, action.clone());
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    indexed.move_object(donor, Zone::Graveyard);
    use_acquired(&mut indexed, action);
    assert_eq!(indexed.counter_count(target, CounterKind::PlusOne), 2);
    raw.state.step = Step::End;
    act(&mut raw, Action::Pass);
    act(&mut raw, Action::Pass);
    assert!(raw.observe(Player::P1).self_granted_abilities.is_none());
    assert_eq!(raw.object_ref(target), recipient);
    assert_eq!(raw.counter_count(target, CounterKind::PlusOne), 2);
}

#[test]
fn once_per_turn_grants_fund_independently_of_used_printed_slot_and_each_other() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRINTED_ONCE),
        (Card::LlanowarElves, &GRANTED_ONCE),
    ]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
    use_printed(&mut g, source);
    assert_eq!(g.state.objects[source as usize].used_abilities, 1);
    let first = acquire(&mut g, source);
    let second = acquire(&mut g, source);
    let before = g.snapshot();
    assert!(g.legal_actions().contains(&first));
    assert!(g.legal_actions().contains(&second));
    assert_eq!(
        g.snapshot(),
        before,
        "funding does not alter real slot history"
    );
    use_acquired(&mut g, first.clone());
    reject(&mut g, first.clone());
    assert!(g.legal_actions().contains(&second));
    use_acquired(&mut g, second.clone());
    reject(&mut g, second);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 5);
    assert_eq!(g.state.objects[source as usize].used_abilities, 1);
    g.state.turn += 1;
    assert!(
        g.legal_actions().contains(&first),
        "a new turn resets each acquired once-per-turn use"
    );
}

#[test]
fn exhaust_grants_fund_independently_of_a_used_copy_slot_and_survive_owned_restore() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRINTED_ONCE),
        (Card::GoblinPiker, &COPIED_EXHAUST),
        (Card::LlanowarElves, &GRANTED_EXHAUST),
    ]);
    let mut parent = scenario(Player::P0);
    let source = put(&mut parent, Player::P0, "Grizzly Bears", Zone::Battlefield);
    use_printed(&mut parent, source);
    parent.apply_temporary_copy(
        parent.object_ref(source),
        CopyRecipe::new(Card::GoblinPiker),
        CopyDeadline::EndOfTurn,
    );
    use_printed(&mut parent, source);
    assert_eq!(parent.state.objects[source as usize].used_abilities, 1);
    let first = acquire(&mut parent, source);
    let second = acquire(&mut parent, source);
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == first)
        .expect("unused acquired instance remains legal");
    let actor = indexed.actor().unwrap();
    let revision = indexed.revision();
    act(&mut raw, first.clone());
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    drop(parent);
    pay(&mut raw);
    settle(&mut raw);
    pay(&mut indexed);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    reject(&mut raw, first.clone());
    use_acquired(&mut raw, second.clone());
    reject(&mut raw, second);
    assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 6);
    raw.state.turn += 1;
    reject(&mut raw, first.clone());
    indexed.restore(&saved).unwrap();
    assert!(indexed.legal_actions().contains(&first));
    assert_eq!(indexed.state.objects[source as usize].used_abilities, 1);
    assert_eq!(indexed.counter_count(source, CounterKind::PlusOne), 2);
}

#[test]
fn acquired_target_discount_and_additional_tap_cost_share_one_projected_payment_context() {
    const GRANTED_TARGET: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 16,
                        nonland: false,
                        other: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            ..activation(false, true, 2)
        }],
        extras: &CardExtras {
            self_granted_activation_templates: &[0],
            activation_target_counter_discounts: &[(0, CounterKind::PlusOne)],
            ..CardExtras::EMPTY
        },
        ..GRANTED_ONCE
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRINTED_ONCE),
        (Card::LlanowarElves, &GRANTED_TARGET),
    ]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
    use_printed(&mut g, source);
    let target = put(&mut g, Player::P1, "Goblin Piker", Zone::Battlefield);
    g.add_counter(target, CounterKind::PlusOne, 1);
    let fuel = put(
        &mut g,
        Player::P0,
        "Cultivator's Caravan",
        Zone::Battlefield,
    );
    let action = acquire(&mut g, source);
    g.state.players[0].mana = [0; 6];
    reject(&mut g, action.clone());
    let mana = put(&mut g, Player::P0, "Forest", Zone::Battlefield);
    assert!(
        g.legal_actions().contains(&action),
        "reserve Caravan for the additional tap and use Forest for the discounted total"
    );
    act(&mut g, action.clone());
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    let fuel_reference = g.object_ref(fuel);
    act(
        &mut g,
        Action::ChooseAdditionalCost {
            object: fuel_reference,
        },
    );
    if g.legal_actions()
        .contains(&Action::FinishAdditionalCostGroup)
    {
        act(&mut g, Action::FinishAdditionalCostGroup);
    }
    act(&mut g, Action::TapMana { card: mana });
    pay(&mut g);
    settle(&mut g);
    assert!(g.state.objects[fuel as usize].tapped && g.state.objects[mana as usize].tapped);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 3);
    reject(&mut g, action);
}

fn with_counter_payment(mut action: Action, counter_payment: Counters) -> Action {
    let Action::AnnounceSelfGrantedAbility {
        counter_payment: payment,
        ..
    } = &mut action
    else {
        unreachable!()
    };
    *payment = counter_payment;
    action
}

#[test]
fn acquired_exhaust_remove_one_counter_pays_before_putting_two_and_zero_cannot_start() {
    const REMOVE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::PlusOne), 1)),
                ..ActivationCost::ZERO
            },
            ..activation(true, false, 2)
        }],
        ..GRANTED_EXHAUST
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRINTED_ONCE),
        (Card::LlanowarElves, &REMOVE),
    ]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
    let empty = acquire(&mut g, source);
    let action = with_counter_payment(empty.clone(), Counters::of(CounterKind::PlusOne, 1));
    reject(&mut g, action.clone());
    reject(&mut g, empty.clone());
    g.add_counter(source, CounterKind::PlusOne, 1);
    assert!(g.legal_actions().contains(&action));
    reject(&mut g, empty);
    reject(
        &mut g,
        with_counter_payment(action.clone(), Counters::of(CounterKind::Charge, 1)),
    );
    act(&mut g, action.clone());
    assert_eq!(
        g.state.announcing.as_ref().unwrap().counter_payment,
        Counters::of(CounterKind::PlusOne, 1)
    );
    assert_eq!(
        g.counter_count(source, CounterKind::PlusOne),
        1,
        "declaring a payment does not remove it early"
    );
    pay(&mut g);
    assert_eq!(
        g.counter_count(source, CounterKind::PlusOne),
        0,
        "the cost is paid before resolution"
    );
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    reject(&mut g, action);
}

#[test]
fn acquired_wildcard_counter_payment_keeps_its_kind_in_owned_raw_index_branches() {
    const REMOVE_ANY: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                remove: Some((None, 1)),
                ..ActivationCost::ZERO
            },
            ..activation(false, false, 2)
        }],
        ..GRANTED_ONCE
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRINTED_ONCE),
        (Card::LlanowarElves, &REMOVE_ANY),
    ]);
    let mut parent = scenario(Player::P0);
    let source = put(&mut parent, Player::P0, "Grizzly Bears", Zone::Battlefield);
    parent.add_counter(source, CounterKind::PlusOne, 1);
    parent.add_counter(source, CounterKind::Charge, 1);
    let base = acquire(&mut parent, source);
    let plus = with_counter_payment(base.clone(), Counters::of(CounterKind::PlusOne, 1));
    let charge = with_counter_payment(base, Counters::of(CounterKind::Charge, 1));
    assert!(parent.legal_actions().contains(&plus));
    assert!(parent.legal_actions().contains(&charge));
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut other = parent.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == charge)
        .unwrap();
    let actor = indexed.actor().unwrap();
    let revision = indexed.revision();
    act(&mut raw, charge);
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(
        indexed.state.announcing.as_ref().unwrap().counter_payment,
        Counters::of(CounterKind::Charge, 1)
    );
    drop(parent);
    pay(&mut raw);
    pay(&mut indexed);
    assert_eq!(raw.counter_count(source, CounterKind::Charge), 0);
    assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 1);
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.counter_count(source, CounterKind::PlusOne), 3);
    act(&mut other, plus);
    pay(&mut other);
    settle(&mut other);
    assert_eq!(other.counter_count(source, CounterKind::PlusOne), 2);
    assert_eq!(other.counter_count(source, CounterKind::Charge), 1);
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.counter_count(source, CounterKind::Charge), 1);
    assert_eq!(indexed.counter_count(source, CounterKind::PlusOne), 1);
}

#[test]
fn empty_acquired_counter_receipts_preserve_inherited_action_wire_and_nonempty_round_trips() {
    let action = Action::AnnounceSelfGrantedAbility {
        source: ObjectRef {
            card: 17,
            generation: 2,
        },
        grant_timestamp: 31,
        counter_payment: Counters::default(),
    };
    let old = serde_json::json!({
        "kind":"AnnounceSelfGrantedAbility",
        "source":{"card":17,"generation":2},
        "grant_timestamp":31,
    });
    assert_eq!(serde_json::to_value(&action).unwrap(), old);
    assert_eq!(serde_json::from_value::<Action>(old).unwrap(), action);
    let action = with_counter_payment(action, Counters::of(CounterKind::Charge, 1));
    let json = serde_json::to_value(&action).unwrap();
    assert!(json.get("counter_payment").is_some());
    assert_eq!(serde_json::from_value::<Action>(json).unwrap(), action);
}
