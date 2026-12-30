const OWN_TURN_HEXPROOF: KeywordGrant =
    KeywordGrant::matching(CreatureFilter::YOURS, Keywords::HEXPROOF).during_your_turn();
const STATIC_GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(OWN_TURN_HEXPROOF)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCombatDamageByGreaterToughness],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    static_groups: STATIC_GROUPS,
    ..CardRules::EMPTY
};
