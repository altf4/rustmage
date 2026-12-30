// Direct typed behavior from the pinned Oracle and XMage sources.
const GRAVEYARD_CREATURES: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter::graveyard(CastRelation::Any, CREATURE_KIND)),
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(GRAVEYARD_CREATURES),
    toughness: Some(GRAVEYARD_CREATURES),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
    }],
    extras: &CardExtras {
        adventure_spell: Some(Card(5549)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
