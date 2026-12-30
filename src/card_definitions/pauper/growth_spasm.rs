pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::create_tokens(Card::from_catalogue_id(13274), 1),
        ],
    ),
    ..CardRules::EMPTY
};
