// Direct Oracle/XMage port: one printed continuous effect spans its layers.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(CREATURE_KIND | LAND_KIND | PLANESWALKER_KIND))),
    keywords: Keywords::NONE,
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | LAND_KIND | PLANESWALKER_KIND,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::Land,
                creature_types: &[],
                colors: &[],
                base: None,
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::attached_mana(0, ManaProduction::Fixed([0, 0, 0, 0, 0, 1])),
        ],
    }],
    ..CardRules::EMPTY
};
