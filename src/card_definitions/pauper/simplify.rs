pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter {
                kinds: ENCHANTMENT_KIND,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    ),
    ..CardRules::EMPTY
};
