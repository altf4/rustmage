pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    activated: &ActivatedAbility::reconfigure(generic(5)),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
            StaticAbilityFragment::attachment_stats(3, 2),
        ],
    }],
    ..CardRules::EMPTY
};
