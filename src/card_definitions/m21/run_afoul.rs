pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::sacrifice(
            PlayerSet::Targeted,
            SacrificeFilter {
                keywords: Keywords::FLYING,
                ..SacrificeFilter::CREATURE
            },
            1,
        )],
    ),
    ..CardRules::EMPTY
};
