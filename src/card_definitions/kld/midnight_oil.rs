pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Hour, 7)]),
        }],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSizeBySourceCounters(
            CounterKind::Hour,
        )],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::AtStep {
                step: TriggerStep::Draw,
                relation: CastRelation::You,
            },
            &[
                Instruction::draw(1),
                Instruction::RemoveCountersOfKind {
                    subject: Subject::Source,
                    kind: CounterKind::Hour,
                    amount: AmountValue::Fixed(2),
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Discarded {
                relation: CastRelation::You,
                one_or_more: false,
            },
            &[Instruction::lose_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
