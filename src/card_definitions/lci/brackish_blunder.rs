const MAP: Card = Card::from_catalogue_id(5284);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RememberTargetTapped,
            Instruction::RETURN_TO_HAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(MAP, 1),
        ],
    ),
    ..CardRules::EMPTY
};
