pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::SelectLibrary(LibrarySelectionSpec {
                look: 5,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Color(ChoiceColor::White),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
