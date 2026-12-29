pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Omen, 3)],
        ..CardExtras::TRANSFORMING
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Keep,
            },
            look: LibraryLook::Fixed(2),
            destination: LibraryPickDestination::Graveyard,
            public: false,
            maximum_mana_value: None,
        })],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureCardEntersYourGraveyard,
        &[
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Omen,
                skip: 0,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Omen),
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
