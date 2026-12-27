pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::DiscardRandom(PlayerSet::Targeted, 1)],
    ),
    ..CardRules::EMPTY
};
