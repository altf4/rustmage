pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        // Retain a private look even if the top card cannot be put into play.
        &[Instruction::SelectLibraryToRememberEntryCount {
            effect: LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: None,
            },
            kinds: LAND_KIND,
        }],
    )],
    ..CardRules::EMPTY
};
