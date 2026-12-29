pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::at_least(
            StatValue::ControlledCreatureKeywordCount(Keywords::FLYING),
            1,
        ),
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
