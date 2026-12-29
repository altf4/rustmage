pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::create_tokens(Card(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
