const SACRIFICED: StatValue = StatValue::AtLeast {
    value: &StatValue::PermanentsSacrificedThisTurn,
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: SACRIFICED,
    stats: Stats {
        power: 2,
        toughness: 0,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(0, BONUS),
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: SACRIFICED,
                keywords: Keywords::MENACE,
            },
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
