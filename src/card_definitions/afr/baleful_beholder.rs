pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Antimagic Cone",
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
            "Fear Ray",
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::MENACE,
            )],
        ),
    ])])],

    ..CardRules::EMPTY
};
