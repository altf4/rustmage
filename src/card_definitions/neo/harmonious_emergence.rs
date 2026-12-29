pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::your_permanent(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: CastRelation::You,
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCardTypes(1),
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
