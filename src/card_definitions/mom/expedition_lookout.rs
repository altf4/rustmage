const GRAVEYARD_SIZE: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 1,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});
const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &GRAVEYARD_SIZE,
    minimum: 8,
};
const LOOKOUT_ABILITIES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttackWithoutDefenderWhen(StepGuard::Expression {
            value: GRAVEYARD_SIZE,
            minimum: Some(8),
            maximum: None,
        }),
        StaticAbilityFragment::SourceConditionalKeywords {
            condition: THRESHOLD,
            keywords: Keywords::CANT_BE_BLOCKED,
        },
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    static_groups: LOOKOUT_ABILITIES,
    extras: &CardExtras {
        static_ability_groups: LOOKOUT_ABILITIES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
