pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 16 | 64))),
    aura: Some(AuraSpec {
        kinds: 1 | 16 | 64,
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
