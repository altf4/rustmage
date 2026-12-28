pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(8984), 1),
            Instruction::create_tokens(Card::from_catalogue_id(5472), 1),
            Instruction::create_tokens(Card::from_catalogue_id(8983), 1),
        ],
    ),
    ..CardRules::EMPTY
};
