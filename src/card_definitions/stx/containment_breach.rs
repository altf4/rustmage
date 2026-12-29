pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16 | 32)),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 2,
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::create_tokens(Card::from_catalogue_id(8985), 1),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
