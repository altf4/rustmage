pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        &[
            Instruction::DESTROY,
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
