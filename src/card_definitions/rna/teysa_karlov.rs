const TOKENS: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    Keywords::VIGILANCE.union(Keywords::LIFELINK),
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdditionalTriggers {
                scope: AdditionalTriggerScope::ControlledPermanentCreatureDeath,
                condition: StatValue::Fixed(1),
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(TOKENS)],
        },
    ],
    ..CardRules::EMPTY
};
