pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(2),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Graveyard,
            },
        ))],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
            alternatives: &[
                ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Black]),
                ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
