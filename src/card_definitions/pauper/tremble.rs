pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter::LAND,
            1,
        )],
    ),
    ..CardRules::EMPTY
};
