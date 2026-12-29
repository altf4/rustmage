const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Stat {
        value: StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
        factor: 1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NoMaximumHandSize],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Knowledge, 1),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::SourceCounterQuantity(CounterKind::Knowledge),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
