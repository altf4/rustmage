pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastOpponentsIceExileWithSnowMana],
    }],
    extras: &CardExtras {
        snow: true,
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(CounterKind::Ice),
        ),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
