pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ChosenPlaneswalkerHexproof],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ChosenPlaneswalkerDamageLoyaltyFloor],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::PlaneswalkerType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
