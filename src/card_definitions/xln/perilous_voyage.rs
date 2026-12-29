pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::RETURN_TO_HAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 3,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
