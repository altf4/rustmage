// Direct typed behavior from complete Oracle and pinned XMage sources.
const COLORS: AmountValue = AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0)));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::ControlledColors,
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Shuffle,
            },
            look: LibraryLook::UntilNonlandCount(COLORS),
            destination: LibraryPickDestination::ExileCastThisTurn,
            public: true,
            maximum_mana_value: None,
        })],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
