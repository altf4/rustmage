pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Each opponent sacrifices an artifact of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::ARTIFACT,
                1,
            )],
        ),
        SpellMode::untargeted(
            "Each opponent sacrifices an enchantment of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        ),
        SpellMode::untargeted(
            "Each opponent sacrifices a creature with flying of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    keywords: Keywords::FLYING,
                    ..SacrificeFilter::CREATURE
                },
                1,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
