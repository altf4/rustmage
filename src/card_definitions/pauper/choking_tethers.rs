pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(4, TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::may(1), Instruction::Tap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            discard: true,
            generic: 1,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Hand,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
        sorcery: false,
        cycling: true,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
