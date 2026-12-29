pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 32))),
    aura: Some(AuraSpec {
        kinds: 1 | 32,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::Enchantment,
                creature_types: &[],
                colors: &[],
                base: None,
            },
        )],
    }],
    ..CardRules::EMPTY
};
