pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 16))),
    aura: Some(AuraSpec {
        kinds: 17,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttachedUntap(UntapRestriction::ControllerStep),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],

    ..CardRules::EMPTY
};
