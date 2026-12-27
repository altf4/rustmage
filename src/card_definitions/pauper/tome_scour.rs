pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(5))],
    ),
    ..CardRules::EMPTY
};
