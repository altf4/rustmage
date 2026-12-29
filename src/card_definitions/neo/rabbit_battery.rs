pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    activated: &ActivatedAbility::reconfigure(ManaCost::RED),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE),
            StaticAbilityFragment::attachment_stats(1, 1),
        ],
    }],
    ..CardRules::EMPTY
};
