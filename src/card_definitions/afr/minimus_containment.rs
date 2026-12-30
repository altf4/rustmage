const ANY_NONLAND: TargetRule = TargetRule::NONLAND_PERMANENT;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(ANY_NONLAND)),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::TreasureArtifact,
                creature_types: &[],
                colors: &[],
                base: None,
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentMana {
                kinds: 0,
                sacrifice: true,
                production: ManaProduction::any_color(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
