const TWO_DRAWS: StatValue = StatValue::AtLeast {
    value: &StatValue::CardsDrawnThisTurn,
    minimum: 2,
};
const TOUGHNESS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: TWO_DRAWS,
    stats: Stats {
        power: 0,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: TWO_DRAWS,
                keywords: Keywords::VIGILANCE,
            },
            StaticAbilityFragment::ScalingModifier(0, TOUGHNESS),
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[TOUGHNESS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
