pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Each player sacrifices a creature token of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Each,
                SacrificeFilter {
                    tokens: Some(true),
                    ..SacrificeFilter::CREATURE
                },
                1,
            )],
        ),
        SpellMode::untargeted(
            "Each player sacrifices a nontoken creature of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Each,
                SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::CREATURE
                },
                1,
            )],
        ),
        SpellMode::untargeted(
            "Each player sacrifices an enchantment of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Each,
                SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        ),
    ])])],
    ..CardRules::EMPTY
};
