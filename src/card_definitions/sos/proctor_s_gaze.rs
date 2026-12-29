pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
        ],
    ),
    ..CardRules::EMPTY
};
