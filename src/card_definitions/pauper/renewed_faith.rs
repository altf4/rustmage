pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 6)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            discard: true,
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Hand,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        sorcery: false,
        cycling: true,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
