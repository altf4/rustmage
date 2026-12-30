const PHYREXIAN_RESTRICTIONS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellCastLimitExceptCreatureType {
            maximum: std::num::NonZeroU64::MIN,
            subtype: "Phyrexian",
        }],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CreaturesEnterTappedExceptSubtype(
            "Phyrexian",
        )],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: PHYREXIAN_RESTRICTIONS,
    ..CardRules::EMPTY
};
