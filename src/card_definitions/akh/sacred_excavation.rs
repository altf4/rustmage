pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::HasCycling,
            },
        ),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
