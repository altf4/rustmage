pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            ),
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Stack,
                position: LibraryPosition::Bottom,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
