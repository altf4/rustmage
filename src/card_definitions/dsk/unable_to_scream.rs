pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCardTypes(CREATURE_KIND | ARTIFACT_KIND),
                    creature_types: &["Toy"],
                    colors: &[],
                    base: Some((0, 2)),
                }),
                StaticAbilityFragment::RemoveAttachedAbilities,
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedFaceUpProhibited],
        },
    ],
    ..CardRules::EMPTY
};
