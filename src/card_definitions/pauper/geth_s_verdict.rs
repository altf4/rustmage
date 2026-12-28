pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
