pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(
                    CREATURE_KIND | LAND_KIND | PLANESWALKER_KIND,
                ),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ),
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpendAnyColorForSpellKinds(
            PLANESWALKER_KIND,
        )],
    }],
    ..CardRules::EMPTY
};
