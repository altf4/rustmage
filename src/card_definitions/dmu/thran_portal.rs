pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtMostTwo,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::ChosenBasicLandTypeInAddition],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SourceManaActivationAdditionalLife(1)],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::BasicLandType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
