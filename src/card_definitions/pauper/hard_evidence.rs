pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(15264), 1),
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
