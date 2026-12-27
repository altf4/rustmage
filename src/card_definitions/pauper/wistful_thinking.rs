pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Draw(PlayerSet::Targeted, 2),
            Instruction::Discard(PlayerSet::Targeted, 4),
        ],
    ),
    ..CardRules::EMPTY
};
