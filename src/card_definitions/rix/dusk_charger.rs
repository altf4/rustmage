const BLESSING: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::HasCitysBlessing,
    stats: Stats {
        power: 2,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Ascend],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BLESSING)],
        },
    ],
    ..CardRules::EMPTY
};
