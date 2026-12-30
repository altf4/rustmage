pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::OtherSpellsCastThisTurn,
                minimum: 1,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
