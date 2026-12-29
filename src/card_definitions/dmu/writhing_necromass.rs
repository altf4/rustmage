pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Any,
            guard: StepGuard::Always,
            amount: SpellReductionAmount::Stat {
                value: StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                factor: 1,
            },
        })],
    }],
    ..CardRules::EMPTY
};
