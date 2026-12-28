pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter {
                kinds: 32,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    ),
    ..CardRules::EMPTY
};
