pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[
            Instruction::Draw(PlayerSet::Targeted, 2),
            Instruction::LoseLife(PlayerSet::Targeted, 2),
        ],
    ),
    ..CardRules::EMPTY
};
