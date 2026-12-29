pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::DEATHTOUCH.union(Keywords::MENACE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: StatValue::Sum(&[
                    StatValue::Count(CountFilter::exile(CastRelation::You, CREATURE_KIND)),
                    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                ]),
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
