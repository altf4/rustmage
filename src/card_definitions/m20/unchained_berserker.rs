const ATTACK_BONUS: ScalingModifier = ScalingModifier::source(StatValue::SourceAttacking, 2, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::PROTECTION_WHITE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ATTACK_BONUS)],
    }],
    ..CardRules::EMPTY
};
