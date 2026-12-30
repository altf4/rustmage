// Oracle replaces creature subtypes and colors, preserving other card types.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::Preserve,
                creature_types: &["Fish"],
                colors: &[ChoiceColor::Blue],
                base: Some((0, 1)),
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
        ],
    }],
    ..CardRules::EMPTY
};
