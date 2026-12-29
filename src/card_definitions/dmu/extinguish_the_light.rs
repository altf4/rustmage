pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::Destroy,
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 4,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
