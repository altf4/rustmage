const RETURN: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object(ObjectTarget {
        kinds: PERMANENT_KINDS,
        nonland: true,
        ..ObjectTarget::YOUR_GRAVEYARD
    }),
    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5622), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(2),
                event: &TriggerCondition::FilteredEntersBatchYou {
                    predicate: EntryPredicate::NoncreatureNonland,
                    other: false,
                },
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(3),
            targets: one(RETURN),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 0,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(2)],
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 4,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(3)],
        },
    ],
    ..CardRules::EMPTY
};
