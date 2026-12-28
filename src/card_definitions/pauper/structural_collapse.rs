pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::ARTIFACT, 1),
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::LAND, 1),
            Instruction::damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
