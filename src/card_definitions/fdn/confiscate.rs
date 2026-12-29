// Direct typed port of Confiscate: its static ability starts in layer two.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(PERMANENT_KINDS))),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Control,
        fragments: &[StaticAbilityFragment::ControlAttached],
    }],
    ..CardRules::EMPTY
};
