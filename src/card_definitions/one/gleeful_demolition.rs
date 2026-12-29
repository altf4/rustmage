pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[
            Instruction::DestroyThenRememberIfControlled,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5343), 3),
        ],
    ),
    ..CardRules::EMPTY
};
