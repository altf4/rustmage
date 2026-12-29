const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::GraveyardCards,
        minimum: 7,
    },
    stats: Stats {
        power: 3,
        toughness: 3,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
