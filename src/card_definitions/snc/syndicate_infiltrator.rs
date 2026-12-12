const DISTINCT: StatValue = StatValue::DistinctManaValues(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});

const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &DISTINCT,
    minimum: 5,
};
const BOOST: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: THRESHOLD,
    stats: Stats {
        power: 2,
        toughness: 2,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, BOOST)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BOOST],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
