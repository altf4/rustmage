pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutColors(4),
        }),
        &[
            Instruction::Destroy,
            Instruction::create_tokens(Card::from_catalogue_id(15269), 1),
        ],
    ),
    ..CardRules::EMPTY
};
