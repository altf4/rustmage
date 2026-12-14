pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::DrawHalfLibraryRoundedUp(PlayerSet::Targeted),
            Instruction::LoseHalfLifeRoundedUp(PlayerSet::Targeted),
        ],
    ),
    ..CardRules::EMPTY
};
