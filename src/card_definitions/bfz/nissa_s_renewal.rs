pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 3, true)),
            Instruction::gain_life(7),
        ],
    ),
    ..CardRules::EMPTY
};
