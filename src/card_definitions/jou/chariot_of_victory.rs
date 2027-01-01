pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::FIRST_STRIKE
                .union(Keywords::TRAMPLE)
                .union(Keywords::HASTE),
        )],
    }],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
