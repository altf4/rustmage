pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::TapPermanentsAndPreventPlayersNextUntap {
            players: PlayerSet::Targeted,
            kinds: CREATURE_KIND,
        }],
    ),
    ..CardRules::EMPTY
};
