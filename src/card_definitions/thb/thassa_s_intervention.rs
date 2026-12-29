pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a random order.",
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::ChosenX,
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        },
        SpellMode {
            text: "Counter target spell unless its controller pays twice {X}.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::CounterUnlessPay {
                amount: AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            }],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
