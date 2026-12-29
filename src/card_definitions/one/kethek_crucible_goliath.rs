const LOWER_CREATURE: LibrarySelectionFilter = LibrarySelectionFilter::AllOf(&[
    LibrarySelectionFilter::Kinds(CREATURE_KIND),
    LibrarySelectionFilter::Nonlegendary,
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter::OTHER_CREATURE,
                SacrificeValue::ManaValue,
                1,
            ),
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LOWER_CREATURE,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatchBelowManaValue {
                    filter: LOWER_CREATURE,
                    bound: AmountValue::ResolutionSacrificedManaValue,
                },
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    )],
    ..CardRules::EMPTY
};
