const PREVENTION: ReplacementSpec = ReplacementSpec::PreventDamageToEquippedCreature(2);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENTION)],
    }],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
