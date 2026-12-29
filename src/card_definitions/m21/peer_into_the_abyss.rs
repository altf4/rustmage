pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::DrawHalfLibraryRoundedUp(PlayerSet::Targeted),
            Instruction::LoseLifeFraction {
                players: PlayerSet::Targeted,
                fraction: LifeFraction::HalfRoundedUp,
            },
        ],
    ),
    ..CardRules::EMPTY
};
