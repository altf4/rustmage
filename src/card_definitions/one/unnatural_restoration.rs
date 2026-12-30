pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
