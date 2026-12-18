pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a random order.",
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::ChosenX,
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
        },
        SpellMode {
            text: "Counter target spell unless its controller pays twice {X}.",
            targets: one(TargetRule::Spell),
            program: &[Instruction::CounterUnlessPayScaled {
                amount: AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
                exile: false,
            }],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
