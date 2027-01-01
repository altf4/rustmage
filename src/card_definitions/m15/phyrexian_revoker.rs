pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandCardName),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NamedActivationsProhibited],
    }],
    ..CardRules::EMPTY
};
