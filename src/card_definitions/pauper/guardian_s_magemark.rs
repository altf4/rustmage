pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupRecipientScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::SourceEnchanted,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],

    ..CardRules::EMPTY
};
