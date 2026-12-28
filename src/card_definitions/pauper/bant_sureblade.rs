// A mono- or colorless source is absent from the total and needs only one match.
const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::Sum(&[
            StatValue::MulticoloredPermanentsYouControl,
            StatValue::SourceColorCountMatches(ColorCount::Exactly(0)),
            StatValue::SourceColorCountMatches(ColorCount::Exactly(1)),
        ]),
        minimum: 2,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(0, BONUSES[0]),
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::AtLeast {
                    value: &StatValue::Sum(&[
                        StatValue::MulticoloredPermanentsYouControl,
                        StatValue::SourceColorCountMatches(ColorCount::Exactly(0)),
                        StatValue::SourceColorCountMatches(ColorCount::Exactly(1)),
                    ]),
                    minimum: 2,
                },
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 0,
            colored: [1, 1, 0, 0, 0, 0],
        }],
        scaling_modifiers: BONUSES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
