pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::ZERO)
        },
        one(TargetRule::YOUR_ABILITY),
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 1,
            },
            Instruction::ActivationCannotBeCopied,
            Instruction::CopyTargetAbility {
                group: 0,
                amount: AmountValue::ChosenX,
            },
        ],
    )],
    ..CardRules::EMPTY
};
