pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(CREATURE_KIND | ENCHANTMENT_KIND))),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | ENCHANTMENT_KIND,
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
