pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfRepeatedApproachFromOwnHand { skip: 2 },
            Instruction::WinGame,
            Instruction::Skip(2),
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Stack,
                position: LibraryPosition::FromTop(7),
            },
            Instruction::gain_life(7),
        ],
    ),
    extras: &CardExtras {
        record_approach_cast: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
