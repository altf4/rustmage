const ARTIFACT: ScalingModifier =
    ScalingModifier::source(StatValue::ControlsEachPermanentType(16), 1, 1);
const ENCHANTMENT: ScalingModifier = ScalingModifier {
    value: StatValue::ControlsEachPermanentType(32),
    ..ARTIFACT
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(ARTIFACT)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(ENCHANTMENT)],
        },
    ],
    ..CardRules::EMPTY
};
