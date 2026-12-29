pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::MENACE.union(Keywords::DEATHTOUCH)).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        other: false,
                        basic: false,
                        cards_only: true,
                    }),
                    minimum: 4,
                },
            ),
        )],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Gray Slaad // Entropic Decay"),
        adventure_spell: Some(Card(16544)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
