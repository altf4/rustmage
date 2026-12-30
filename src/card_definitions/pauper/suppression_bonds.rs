pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::NONLAND_PERMANENT)),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK,
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],

    ..CardRules::EMPTY
};
