pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter {
                kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    ),
    ..CardRules::EMPTY
};
