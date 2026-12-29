// Directly authored from the paired Oracle and pinned XMage sources.
const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentEntryTurnKeywords(
            Keywords::HEXPROOF,
        )],
    },
    StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::YOUR_CREATURE),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
