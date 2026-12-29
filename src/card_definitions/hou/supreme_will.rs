pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter unless its controller pays three",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay(CounterSubject::Targets, 3)],
        },
        SpellMode {
            text: "Look at the top four cards",
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomAny,
                },
            ))],
        },
    ]),
    ..CardRules::EMPTY
};
