pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),

    keywords: Keywords::CANT_BLOCK,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter {
                required_kinds: CREATURE_KIND,
                ..CreatureFilter::OTHER_YOURS.with_subtype("Zombie")
            }],
            value: StatValue::Fixed(1),
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    extras: &CardExtras {
        self_graveyard_generic_increase: Some(StatValue::Count(CountFilter {
            other: true,
            ..CountFilter::in_your_graveyard(CREATURE_KIND)
        })),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
