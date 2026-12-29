const GATES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Gate"),
    basic: false,
    other: false,
    cards_only: false,
});
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: GATES,
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE.union(Keywords::TRAMPLE)).when(
                    StatValue::AtLeast {
                        value: &GATES,
                        minimum: 2,
                    },
                ),
            )],
        },
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
        },
    ],
    ..CardRules::EMPTY
};
