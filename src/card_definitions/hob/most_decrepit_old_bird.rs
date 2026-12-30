pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                },
                1,
                1,
            ),
        )],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Most Decrepit Old Bird // Speak Secrets"),
        adventure_spell: Some(Card(5192)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
