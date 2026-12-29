pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::damage(5),
            Instruction::create_tokens(Card::from_catalogue_id(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
