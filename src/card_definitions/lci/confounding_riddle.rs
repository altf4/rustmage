pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.",
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
            ))],
        ),
        SpellMode {
            text: "Counter target spell unless its controller pays {4}.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay::<4>(
                CounterSubject::Targets,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
