const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 31,
                amount: 1,
            })],
            guard: ActivationGuard::ControlPermanentKinds(16),
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
