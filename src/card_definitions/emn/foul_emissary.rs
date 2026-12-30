pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::enters(
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfSacrificedDuringEmergeCast,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(15992),
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
