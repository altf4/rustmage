const REDUCTIONS: &[SpellReduction] = &[
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::Expression {
            value: StatValue::Count(CountFilter {
                subtype: Some("Spirit"),
                ..CountFilter::controlled(0)
            }),
            minimum: Some(1),
            maximum: None,
        },
    },
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::Expression {
            value: StatValue::Count(CountFilter::controlled(32)),
            minimum: Some(1),
            maximum: None,
        },
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay(CounterSubject::Targets, 3)],
    ),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(REDUCTIONS[0])],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(REDUCTIONS[1])],
        },
    ],
    ..CardRules::EMPTY
};
