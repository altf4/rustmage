const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
