const BONUS: Stats = Stats {
    power: 1,
    toughness: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE),
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
