const ATTACK_BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::SourceAttacking,
    stats: Stats {
        power: 2,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::PROTECTION_WHITE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, ATTACK_BONUS)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[ATTACK_BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
