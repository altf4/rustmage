pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Shuffle,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::Hand,
            public: false,
            maximum_mana_value: Some(AmountValue::ConvokingCreatures),
        })],
    }],
    ..CardRules::EMPTY
};
