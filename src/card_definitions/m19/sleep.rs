pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::TapPermanentsAndPreventPlayersNextUntap {
            players: PlayerSet::Targeted,
            kinds: 1,
        }],
    ),
    ..CardRules::EMPTY
};
