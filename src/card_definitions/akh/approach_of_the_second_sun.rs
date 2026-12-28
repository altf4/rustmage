pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfRepeatedApproachFromOwnHand { skip: 2 },
            Instruction::WinGame,
            Instruction::Skip(2),
            Instruction::PutStackSourceNthFromTop(7),
            Instruction::GainLife(PlayerSet::Controller, 7),
        ],
    ),
    extras: &CardExtras {
        record_approach_cast: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
