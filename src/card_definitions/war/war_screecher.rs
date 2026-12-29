pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 5,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            1,
            1,
        )],
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
