// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create two Monks",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5486), 2)],
        },
        SpellMode {
            text: "Pump up to two creatures",
            targets: TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
        SpellMode {
            text: "Destroy a large creature",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(2),
            turn: CostTurn::Any,
            guard: StepGuard::Threshold {
                value: StepValue::SpellsCast,
                minimum: Some(1),
                maximum: None,
            },
        })],
    }],
    ..CardRules::EMPTY
};
