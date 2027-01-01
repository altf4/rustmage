pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::NonlandPermanent,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Shuffle,
            },
            look: LibraryLook::ChosenX,
            destination: LibraryPickDestination::Battlefield,
            public: true,
            maximum_mana_value: Some(AmountValue::ChosenX),
        })],
    )],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
