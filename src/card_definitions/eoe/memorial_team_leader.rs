pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::OTHER_YOURS],
            value: StatValue::ControllerTurn,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    extras: &CardExtras {
        warp_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
