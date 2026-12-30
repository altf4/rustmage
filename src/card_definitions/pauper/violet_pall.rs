pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(colors::BLACK),
        }),
        &[
            Instruction::DESTROY,
            Instruction::create_tokens(Card::from_catalogue_id(15269), 1),
        ],
    ),
    ..CardRules::EMPTY
};
