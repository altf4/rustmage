const OWN_TURN_EQUIPPED: KeywordGrant =
    KeywordGrant::source(Keywords::DOUBLE_STRIKE.union(Keywords::INDESTRUCTIBLE))
        .when(StatValue::SourceEquipmentCount)
        .during_your_turn();
const STATIC: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(OWN_TURN_EQUIPPED)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EquipTargetReduction(2)],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: STATIC,
    ..CardRules::EMPTY
};
