pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachmentManaBonus(
            ManaProduction::ChoiceStat {
                colors: colors::GREEN,
                amount: &StatValue::Count(CountFilter {
                    subtype: Some("Elf"),
                    ..CountFilter::battlefield(CastRelation::Any, 0)
                }),
            },
        )],
    }],

    ..CardRules::EMPTY
};
