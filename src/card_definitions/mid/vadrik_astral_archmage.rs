pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(
            0,
            SpellReduction {
                source_only: false,
                filter: CastFilter::InstantSorcery,
                amount: SpellReductionAmount::SourcePower,
                turn: CostTurn::Any,
                guard: StepGuard::Always,
            },
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DayNightChanged,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: false,
            filter: CastFilter::InstantSorcery,
            amount: SpellReductionAmount::SourcePower,
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        }],
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
