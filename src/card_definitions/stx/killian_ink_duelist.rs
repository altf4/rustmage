const DISCOUNT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControlledSpellsTargetingCreatureReduction(2)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK.union(Keywords::MENACE),
    static_groups: DISCOUNT,
    extras: &CardExtras {
        static_ability_groups: DISCOUNT,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
