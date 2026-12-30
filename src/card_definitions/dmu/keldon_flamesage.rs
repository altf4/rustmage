pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EnlistBonus,
            &[Instruction::ResolveEnlistBonus],
        ),
        TriggeredAbility::attacks(&[
            Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(INSTANT_OR_SORCERY),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::SourcePower),
                destination: LibraryPickDestination::Exile,
                public: false,
                maximum_mana_value: Some(AmountValue::SourcePower),
            }),
            Instruction::CastRememberedExileFree,
        ]),
    ],
    ..CardRules::EMPTY
};
