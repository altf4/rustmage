pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                generic: 0,
                colored: [0, 0, 0, 2, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::CannotBeBlockedThisTurn(Subject::Targets),
                Instruction::ScheduleEndCombatWithTargets {
                    ability: 0,
                    include_source: true,
                },
            ],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                generic: 0,
                colored: [0, 0, 0, 4, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::CannotBeBlockedThisTurn(Subject::Targets),
                Instruction::ScheduleEndCombatWithTargets {
                    ability: 0,
                    include_source: false,
                },
            ],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyDelayedBattlefieldObjects],
    }],
    ..CardRules::EMPTY
};
