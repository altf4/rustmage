const TAP_FOR_COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP_FOR_COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP_FOR_COLORLESS.cost
            },
            program: &[Instruction::IgnoreOpposingPlayerAndCreatureHexproofThisTurn],
            ..TAP_FOR_COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
