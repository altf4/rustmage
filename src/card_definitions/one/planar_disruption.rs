pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(
        CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
    ))),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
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
