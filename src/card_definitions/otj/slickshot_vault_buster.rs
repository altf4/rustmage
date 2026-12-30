const BONUS: ScalingModifier = ScalingModifier::source(StatValue::CommittedCrimeThisTurn, 2, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
