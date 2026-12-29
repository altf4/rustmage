pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),

    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
            Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::FIRST_STRIKE),
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
