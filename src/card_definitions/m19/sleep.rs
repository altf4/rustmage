pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::TapPermanentsAndPreventPlayersNextUntap {
            players: PlayerSet::Targeted,
            kinds: 1,
        }],
    ),
    ..CardRules::EMPTY
};
