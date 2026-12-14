pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayerProtectionFromChosenName],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardName),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
