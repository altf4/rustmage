pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::sacrifice(
            PlayerSet::Targeted,
            SacrificeFilter::ANY,
            1,
        )],
    ),
    ..CardRules::EMPTY
};
