pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedAttacks,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::DefendingCreature,
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Attached,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Tap,
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 0,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],

    ..CardRules::EMPTY
};
