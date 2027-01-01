const FORESTS: CountFilter = CountFilter {
    subtype: Some("Forest"),
    ..CountFilter::controlled(LAND_KIND)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Amount(AmountValue::Stat(StatValue::Count(FORESTS))),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ),
    )])],
    ..CardRules::EMPTY
};
