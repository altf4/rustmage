// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &object(0),
        predicate: &TargetPredicate::Permanent,
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: -1,
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Control,
            fragments: &[StaticAbilityFragment::ControlAttached],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedLegendary],
        },
    ],
    ..CardRules::EMPTY
};
