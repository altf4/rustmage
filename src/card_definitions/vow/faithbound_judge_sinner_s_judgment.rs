pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEFENDER
        .union(Keywords::FLYING)
        .union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::Expression {
                value: StatValue::SourceCounters(CounterKind::Judgment),
                minimum: Some(3),
                maximum: None,
            },
        )],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 5,
            colored: [2, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::SourceCounters(CounterKind::Judgment),
                minimum: None,
                maximum: Some(2),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Judgment,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
