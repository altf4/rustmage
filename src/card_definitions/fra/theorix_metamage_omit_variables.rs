// Direct typed rules from pinned Oracle and XMage; gated pending tests.
const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::GRAVEYARD_CARDS,
    minimum: 7,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                },
                1,
                0,
            )),
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FLYING).when(THRESHOLD),
            ),
        ],
    }],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5451)),
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
