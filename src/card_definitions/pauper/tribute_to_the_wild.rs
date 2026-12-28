pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter {
                kinds: 48,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    ),
    ..CardRules::EMPTY
};
