pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 0),
            StaticAbilityFragment::AttachmentKeywords(
                Keywords::HASTE
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::FIRST_STRIKE),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
