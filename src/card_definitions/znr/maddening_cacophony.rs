pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::Mill(PlayerSet::Opponent, MillAmount::HalfLibraryRoundedUp),
            Instruction::Skip(1),
            Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(8)),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
