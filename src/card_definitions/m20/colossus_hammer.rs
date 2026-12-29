pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(8))],

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(10, 10),
            StaticAbilityFragment::RemoveAttachedKeywords(Keywords::FLYING),
        ],
    }],
    ..CardRules::EMPTY
};
