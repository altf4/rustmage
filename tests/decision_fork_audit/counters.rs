use super::*;
use Instruction::*;

const BODY: CardRules = opener(2, 2);
const KINDS: &[CounterKind] = &[CounterKind::Reach, CounterKind::Vigilance];
const SOURCE: CardRules = CardRules {
    enters: InitialCounters {
        plus_one: 130,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        ..ability(&[
            SourceCounterCost {
                kind: CounterKind::PlusOne,
            },
            ChooseSourceCounterKind(KINDS),
        ])
    }],
    ..BODY
};

pub(super) fn exercise(audit: &mut Audit) {
    source(audit);
    bounded_source(audit);
    distribution(audit);
    distributed_removal(audit);
    distributed_movement(audit);
    simultaneous_sacrifice_x(audit);
    recipient(audit);
    existing_player_counter(audit);
    player_recipient(audit);
    const TOKENS: CardRules = spell(&[
        CreateTokensScaledRememberEntrants {
            token: Card::DrakeToken,
            amount: AmountValue::Fixed(2),
            tapped: false,
        },
        ChooseCounterKindForEachRememberedEntrant(KINDS),
        Proliferate(AmountValue::Fixed(1)),
    ]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &TOKENS).start(audit);
    t.resolve("Opt");
    t.first(K::EntrantCounterKind);
    t.first(K::EntrantCounterKind);
    t.act(Action::FinishProliferate);
}

fn source(audit: &mut Audit) {
    let mut t = Deal::new(&["Grizzly Bears"])
        .rules("Grizzly Bears", &SOURCE)
        .start(audit);
    t.announce_ability("Grizzly Bears", 0);
    let choose = |amount| Action::ChooseSourceCounterAmount { amount };
    t.raw(choose(49), choose(131));
    t.act(choose(65));
    if t.kind() == K::PayCosts {
        t.pay()
    }
    t.pass();
    t.first(K::SourceCounterKind);
}

fn distribution(audit: &mut Audit) {
    const SHARES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 2,
                max: 2,
            }),
            &[Instruction::DistributeCounters {
                total: AmountValue::Fixed(100),
                kind: CounterKind::PlusOne,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .rules("Grizzly Bears", &BODY)
        .rules("Bear Cub", &BODY)
        .rules("Opt", &SHARES)
        .start(audit);
    t.announce("Opt");
    t.target_card("Grizzly Bears");
    t.target_card("Bear Cub");
    let choose = |amount| Action::AllocateTargetAmount { amount };
    t.raw(choose(39), choose(100));
    t.act(choose(50));
    if t.kind() == K::TargetAmount {
        t.act(choose(50))
    }
    t.pay();
    t.pass();
}
fn recipient(audit: &mut Audit) {
    const ADJUST: CardRules = on_creature(&[
        ChooseTargetCounterKindToPut(&CounterPlacementChoice {
            options: KINDS,
            fixed: &[(CounterKind::PlusOne, 1)],
        }),
        ChooseTargetExistingCounterKindToPut,
        AdjustEachTargetCounterKind,
        RemoveAnyTargetCounters,
    ]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt"])
        .rules("Grizzly Bears", &SOURCE)
        .rules("Opt", &ADJUST)
        .start(audit);
    t.cast("Opt", Some(t.target("Grizzly Bears")));
    t.pass();
    t.first(K::TargetCounterKindToPut);
    t.first(K::TargetExistingCounterKindToPut);
    t.first(K::AdjustTargetCounters);
    t.first(K::AdjustTargetCounters);
    let remove = |n| Action::ChooseCounterRemoval {
        counters: Counters::of(CounterKind::PlusOne, n),
    };
    t.raw(remove(23), remove(200));
    t.first(K::TargetCounterRemoval);
}

fn existing_player_counter(audit: &mut Audit) {
    const GIVE: CardRules = spell(&[
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        },
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Experience,
            amount: AmountValue::Fixed(3),
        },
    ]);
    const ADD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[ChooseTargetExistingCounterKindToPut],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Consider", "Opt"])
        .rules("Consider", &GIVE)
        .rules("Opt", &ADD)
        .start(audit);
    t.resolve("Consider");
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::TargetExistingCounterKindToPut);
    t.reject(Action::SelectTargetPlayerCounter {
        counter: PlayerCounterKind::Poison,
    });
    t.act(Action::SelectTargetPlayerCounter {
        counter: PlayerCounterKind::Energy,
    });
    let opponent = &t.game().observe(P1).players[P1.index()];
    assert!(
        opponent
            .other_counters
            .iter()
            .any(|counter| { counter.kind == PlayerCounterKind::Energy && counter.count == 3 })
    );
    assert!(
        opponent
            .other_counters
            .iter()
            .any(|counter| { counter.kind == PlayerCounterKind::Experience && counter.count == 3 })
    );
}

fn distributed_removal(audit: &mut Audit) {
    const DONOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        enters: InitialCounters {
            plus_one: 130,
            ..CardRules::EMPTY.enters
        },
        ..CardRules::EMPTY
    };
    const RECEIVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                RemoveControlledCreatureCounters(CounterKind::PlusOne),
                Instruction::PutCounters {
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
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Hill Giant"])
        .rules("Grizzly Bears", &DONOR)
        .rules("Bear Cub", &DONOR)
        .rules("Hill Giant", &RECEIVER)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Bear Cub");
    t.resolve("Hill Giant");
    t.pass();
    assert_eq!(t.kind(), K::TargetCounterRemoval);
    let donor = t.game().object_ref(t.id("Grizzly Bears"));
    let second = t.game().object_ref(t.id("Bear Cub"));
    t.act(Action::ChooseEffectObject { object: donor });
    let remove = |amount| Action::ChooseCounterRemoval {
        counters: Counters::of(CounterKind::PlusOne, amount),
    };
    t.raw(remove(65), remove(131));
    t.act(remove(130));
    t.act(Action::ChooseEffectObject { object: second });
    t.act(remove(1));
    t.act(Action::FinishTargetCounterRemoval);
    assert_eq!(
        t.game()
            .counter_count(t.id("Hill Giant"), CounterKind::PlusOne),
        262
    );
}

fn simultaneous_sacrifice_x(audit: &mut Audit) {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
            &[TargetsExactlyX, Instruction::DESTROY],
        ),
        extras: &CardExtras {
            additional_cost: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeXPermanents,
                filter: SacrificeFilter::CREATURE,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Tidy Conclusion"])
        .rules("Tidy Conclusion", &SPELL)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Bear Cub");
    t.announce("Tidy Conclusion");
    assert_eq!(t.kind(), K::X);
    t.reject(Action::ChooseX { value: 3 });
    t.act(Action::ChooseX { value: 2 });
    t.target_card("Grizzly Bears");
    t.target_card("Bear Cub");
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }

    let first = t.game().object_ref(t.id("Grizzly Bears"));
    let second = t.game().object_ref(t.id("Bear Cub"));
    let mut chosen = [first, second].into_iter();
    for _ in 0..12 {
        if t.kind() == K::Priority {
            break;
        }
        match t.kind() {
            K::CastCosts => t.pick(|action| matches!(action, Action::ChooseCastCost { .. })),
            K::AdditionalCost => t.act(Action::ChooseAdditionalCost {
                object: chosen.next().expect("exactly two sacrifice selections"),
            }),
            K::PayCosts => t.pay(),
            other => panic!("unexpected nonmana X cost decision {other:?}"),
        }
    }
    assert_eq!(t.kind(), K::Priority);
    assert!(chosen.next().is_none());
    assert_eq!(t.game().object_view(first.card).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(second.card).zone, Zone::Graveyard);
    t.pass();
    assert_eq!(
        t.game().object_view(t.id("Tidy Conclusion")).zone,
        Zone::Graveyard
    );
}

fn distributed_movement(audit: &mut Audit) {
    const DONOR: CardRules = CardRules {
        effect: Effect::Permanent,
        enters: InitialCounters {
            plus_one: 130,
            ..CardRules::EMPTY.enters
        },
        ..CardRules::EMPTY
    };
    const RECEIVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfEnters,
            &[MoveControlledPlusOneCountersToSource],
        )],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Mind Stone", "Hill Giant"])
        .rules("Mind Stone", &DONOR)
        .rules("Hill Giant", &RECEIVER)
        .start(audit);
    t.resolve("Mind Stone");
    t.resolve("Hill Giant");
    t.pass();
    assert_eq!(t.kind(), K::TargetCounterRemoval);
    let donor = t.game().object_ref(t.id("Mind Stone"));
    let receiver = t.game().object_ref(t.id("Hill Giant"));
    let view = t.game().observe(P0).distributed_counter_removal.unwrap();
    assert_eq!(view.move_destination, Some(receiver));
    assert!(t.game().observe(P1).distributed_counter_removal.is_none());
    t.act(Action::ChooseEffectObject { object: donor });
    let amount = |amount| Action::ChooseCounterRemoval {
        counters: Counters::of(CounterKind::PlusOne, amount),
    };
    t.raw(amount(65), amount(131));
    t.act(amount(130));
    assert_eq!(
        t.game().counter_count(donor.card, CounterKind::PlusOne),
        130
    );
    assert_eq!(
        t.game().counter_count(receiver.card, CounterKind::PlusOne),
        0
    );
    assert!(t.game().observe(P1).distributed_counter_removal.is_none());
    t.act(Action::FinishTargetCounterRemoval);
    assert_eq!(t.game().counter_count(donor.card, CounterKind::PlusOne), 0);
    assert_eq!(
        t.game().counter_count(receiver.card, CounterKind::PlusOne),
        130
    );
}

fn player_recipient(audit: &mut Audit) {
    const SEED: CardRules = spell(&[
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Poison,
            amount: AmountValue::Fixed(2),
        },
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(4),
        },
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Experience,
            amount: AmountValue::Fixed(3),
        },
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Rad,
            amount: AmountValue::Fixed(2),
        },
        PutPlayerCountersScaled {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Ticket,
            amount: AmountValue::Fixed(1),
        },
    ]);
    const REMOVE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[RemoveUpToTargetCounters(5)],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Shock"])
        .rules("Opt", &SEED)
        .rules("Shock", &REMOVE)
        .start(audit);
    t.resolve("Opt");
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::TargetCounterRemoval);
    assert_eq!(t.game().actor(), Some(P0));
    let original = t.game().state.players[P1.index()].player_counters();
    t.act(Action::SelectTargetPlayerCounter {
        counter: PlayerCounterKind::Energy,
    });
    let selected = t
        .game()
        .observe(P0)
        .target_player_counter_removal
        .unwrap()
        .selected;
    assert_eq!(selected.energy, 1);
    assert!(t.game().observe(P1).target_player_counter_removal.is_none());
    assert_eq!(
        t.game().state.players[P1.index()].player_counters(),
        original
    );
    t.raw(
        Action::ChoosePlayerCounterRemoval {
            counters: PlayerCounters {
                poison: 2,
                experience: 2,
                ticket: 1,
                ..PlayerCounters::default()
            },
        },
        Action::ChoosePlayerCounterRemoval {
            counters: PlayerCounters {
                poison: 2,
                experience: 3,
                ticket: 1,
                ..PlayerCounters::default()
            },
        },
    );
    t.act(Action::SelectTargetPlayerCounter {
        counter: PlayerCounterKind::Ticket,
    });
    t.act(Action::FinishTargetCounterRemoval);
    assert_eq!(
        t.game().state.players[P1.index()].player_counters(),
        PlayerCounters {
            energy: 3,
            ticket: 0,
            ..original
        }
    );
}

fn bounded_source(audit: &mut Audit) {
    const BOUNDED: CardRules = CardRules {
        activated: &[ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
                base: &TargetRule::CREATURE,
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::PlusOne),
                maximum: None,
            })),
            program: &[
                SourceCounterCost {
                    kind: CounterKind::PlusOne,
                },
                Instruction::RETURN_TO_HAND,
            ],
            ..SOURCE.activated[0]
        }],
        ..SOURCE
    };
    let mut t = Deal::new(&["Grizzly Bears"])
        .rules("Grizzly Bears", &BOUNDED)
        .start(audit);
    t.announce_ability("Grizzly Bears", 0);
    let choose = |amount| Action::ChooseSourceCounterAmount { amount };
    t.raw(choose(17), choose(1));
    t.act(choose(2));
    t.target_card("Grizzly Bears");
    t.finish_payment();
    t.pass();
}

#[test]
fn monstrosity_waits_for_counter_order_and_replays_its_public_designation() {
    const MONSTER: CardRules = CardRules {
        activated: &[ability(&[Monstrosity(AmountValue::Fixed(3))])],
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesMonstrous,
            &[Instruction::gain_life(1)],
        )],
        ..BODY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Grizzly Bears", "Doubling Season", "Hardened Scales"])
        .rules("Grizzly Bears", &MONSTER)
        .start(&mut audit);
    let source = t.id("Grizzly Bears");
    t.resolve("Doubling Season");
    t.resolve("Hardened Scales");
    t.activate("Grizzly Bears", 0);
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    assert!(!t.game().object_view(source).monstrous);
    let scales = t.game().object_ref(t.id("Hardened Scales"));
    t.act(Action::ChooseReplacement {
        source: scales,
        ability: 0,
    });
    assert!(t.game().object_view(source).monstrous);
    assert_eq!(t.game().counter_count(source, CounterKind::PlusOne), 8);
    assert_eq!(t.game().state.stack.last().unwrap().x, Some(3));
    t.pass();
    assert_eq!(t.game().state.players[P0.index()].life, 21);
    drop(t);
    audit.check(&[K::Replacement]);
}
