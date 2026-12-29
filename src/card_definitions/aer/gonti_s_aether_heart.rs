const AWARD_ENERGY: &[Instruction] = &[Instruction::PutPlayerCountersScaled {
    players: PlayerSet::Controller,
    kind: PlayerCounterKind::Energy,
    amount: AmountValue::Fixed(2),
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: AWARD_ENERGY,
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
            targets: TargetPlan::NONE,
            program: AWARD_ENERGY,
        },
    ],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 8,
            }),
            Instruction::ExtraTurn {
                power_up_prohibited: false,
            },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
