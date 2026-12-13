pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::DiscardRememberCount {
                players: PlayerSet::Targeted,
                amount: 2,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::MovedCountShortfall(2)),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
