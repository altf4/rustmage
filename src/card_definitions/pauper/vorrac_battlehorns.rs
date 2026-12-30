pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
            StaticAbilityFragment::AttachmentRule(Keywords::MAX_ONE_BLOCKER),
        ],
    }],

    ..CardRules::EMPTY
};
