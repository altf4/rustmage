const ARTIFACT: ScalingModifier =
    ScalingModifier::source(StatValue::ControlsEachPermanentType(ARTIFACT_KIND), 1, 1);
const ENCHANTMENT: ScalingModifier = ScalingModifier {
    value: StatValue::ControlsEachPermanentType(ENCHANTMENT_KIND),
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
