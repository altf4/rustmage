const ARTIFICERS: CountFilter = CountFilter {
    subtype: Some("Artificer"),
    ..CountFilter::controlled(0)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[
                CreatureFilter {
                    required_kinds: ARTIFACT_KIND,
                    ..CreatureFilter::YOURS
                },
                CreatureFilter::YOURS.with_subtype("Hero"),
            ],
            value: StatValue::Sum(&[
                StatValue::Count(ARTIFICERS),
                StatValue::Count(CountFilter {
                    zone: CountZone::Graveyard,
                    cards_only: true,
                    ..ARTIFICERS
                }),
            ]),
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::White, ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
