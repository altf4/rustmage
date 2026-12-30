pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        &[
            Instruction::DESTROY,
            Instruction::investigate(Card::from_catalogue_id(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
