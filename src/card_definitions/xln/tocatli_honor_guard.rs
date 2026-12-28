pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EntryTriggerSuppression(0, 1)],
    }],
    extras: &CardExtras {
        entry_trigger_suppression: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
