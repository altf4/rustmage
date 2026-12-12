const REDUCTIONS: &[SpellReduction] = &[
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::Expression {
            value: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Spirit"),
                basic: false,
                other: false,
                cards_only: false,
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
            value: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 32,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            }),
            minimum: Some(1),
            maximum: None,
        },
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                generic: 3,
                colored: [0, 0, 0, 0, 0, 0],
            },
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    extras: &CardExtras {
        cost_reductions: REDUCTIONS,
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTIONS[0])],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(1, REDUCTIONS[1])],
        },
    ],
    ..CardRules::EMPTY
};
