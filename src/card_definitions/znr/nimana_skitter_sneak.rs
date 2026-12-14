const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        zone: CountZone::Graveyard,
        relation: 1,
        kind: 0,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    }),
    minimum: 8,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: THRESHOLD,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const THRESHOLD_ABILITY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::SourceConditionalKeywords {
            condition: THRESHOLD,
            keywords: Keywords::MENACE,
        },
        StaticAbilityFragment::ScalingModifier(0, BONUS),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: THRESHOLD_ABILITY,
    extras: &CardExtras {
        static_ability_groups: THRESHOLD_ABILITY,
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
