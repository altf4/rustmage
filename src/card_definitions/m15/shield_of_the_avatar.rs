pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventEquippedDamageByControlledCreatureCount,
        )],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
