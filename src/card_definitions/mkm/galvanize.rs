pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CardsDrawnThisTurn),
                minimum: 2,
                skip: 2,
            },
            Instruction::damage(5),
            Instruction::Skip(1),
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
