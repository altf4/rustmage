pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5301), 1)],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
