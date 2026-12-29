pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::your_permanent(LAND_KIND))),
    aura: Some(AuraSpec {
        kinds: LAND_KIND,
        relation: CastRelation::You,
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCardTypes(CREATURE_KIND),
                    creature_types: &["Spirit"],
                    colors: &[ChoiceColor::Green],
                    base: Some((4, 5)),
                }),
                StaticAbilityFragment::AttachmentKeywords(
                    Keywords::VIGILANCE.union(Keywords::HASTE),
                ),
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SacrificeToProtectAttached],
        },
    ],
    ..CardRules::EMPTY
};
