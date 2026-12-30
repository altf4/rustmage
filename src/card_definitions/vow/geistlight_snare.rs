const REDUCTIONS: &[SpellReduction] = &[
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::at_least(
            StatValue::Count(CountFilter {
                subtype: Some("Spirit"),
                ..CountFilter::controlled(0)
            }),
            1,
        ),
    },
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::at_least(
            StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND)),
            1,
        ),
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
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
