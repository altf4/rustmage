pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    keywords: Keywords::INDESTRUCTIBLE,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 5,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Combination {
                mask: 31,
                amount: 5,
            })],
            sorcery: false,
            cycling: false,
            once_per_turn: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
