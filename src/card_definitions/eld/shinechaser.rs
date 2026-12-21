const ARTIFACT: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::ControlsEachPermanentType(16),
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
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
            fragments: &[StaticAbilityFragment::ScalingModifier(0, ARTIFACT)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(1, ENCHANTMENT)],
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: &[ARTIFACT, ENCHANTMENT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
