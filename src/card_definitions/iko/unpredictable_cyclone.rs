pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceCyclingDrawWithSharedTypeCast],
    }],
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
