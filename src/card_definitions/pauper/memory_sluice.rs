pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4))],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 0,
        }],
        has_conspire: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
