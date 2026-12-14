const OPPONENT_GRAVEYARD: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 1,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});
const THRESHOLD_BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &OPPONENT_GRAVEYARD,
        minimum: 8,
    },
    stats: Stats {
        power: 3,
        toughness: 0,
    },
};

const THRESHOLD_ABILITY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(0, THRESHOLD_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    static_groups: THRESHOLD_ABILITY,
    extras: &CardExtras {
        static_ability_groups: THRESHOLD_ABILITY,
        scaling_modifiers: &[THRESHOLD_BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
