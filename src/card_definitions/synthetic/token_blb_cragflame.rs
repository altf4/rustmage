const BOOST: Stats = Stats {
    power: 1,
    toughness: 1,
};
const KEYWORDS: Keywords = Keywords::VIGILANCE
    .union(Keywords::TRAMPLE)
    .union(Keywords::HASTE);
const EQUIPPED: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(BOOST),
        StaticAbilityFragment::AttachmentKeywords(KEYWORDS),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: EQUIPPED,
    ..CardRules::EMPTY
};
