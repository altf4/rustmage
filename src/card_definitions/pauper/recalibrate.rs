pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::CardsDiscardedThisTurn,
                minimum: 1,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
