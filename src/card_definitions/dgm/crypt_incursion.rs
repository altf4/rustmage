pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::ExileGraveyardKindsRememberCount {
                players: PlayerSet::Targeted,
                kinds: CREATURE_KIND,
            },
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 3,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
