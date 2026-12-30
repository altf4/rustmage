pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::INDESTRUCTIBLE),
            },
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(1),
            turn: CostTurn::Any,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Turtle"),
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        })],
    }],
    ..CardRules::EMPTY
};
