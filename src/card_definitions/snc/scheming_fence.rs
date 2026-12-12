pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EntryChosenPermanentActivationsProhibited],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::InheritChosenPermanentNonloyaltyActivationsWithAnyColor,
            ],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OptionalNonlandPermanent),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
