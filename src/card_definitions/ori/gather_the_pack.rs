const fn gather(maximum: u16) -> Instruction {
    Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            count: LibrarySelectionCount::Fixed(maximum),
            filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::Graveyard,
        },
        look: LibraryLook::Fixed(5),
        destination: LibraryPickDestination::Hand,
        public: true,
        maximum_mana_value: None,
    })
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND)),
                    2,
                ),
                skip: 2,
            },
            gather(2),
            Instruction::Skip(1),
            gather(1),
        ],
    ),
    ..CardRules::EMPTY
};
