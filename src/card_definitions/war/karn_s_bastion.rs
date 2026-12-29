const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
