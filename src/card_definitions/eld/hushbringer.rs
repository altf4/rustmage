pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::EntryTriggerSuppression(0, 1),
            StaticAbilityFragment::CreatureDeathTriggerSuppression,
        ],
    }],
    extras: &CardExtras {
        entry_trigger_suppression: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
