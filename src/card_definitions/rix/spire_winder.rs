// Direct typed behavior from the paired Oracle and pinned XMage sources.
const GROWTH: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::HasCitysBlessing,
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Ascend],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, GROWTH)],
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: &[GROWTH],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
