// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::EACH_BEGINNING_OF_COMBAT,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_for(PlayerSet::Active, 3),
                Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1)),
                Instruction::ProhibitAttacksThisTurn(PlayerSet::Active),
                Instruction::put_counters(Subject::Source, CounterKind::Peace, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Peace), 12),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::WinGame],
        },
    ],
    ..CardRules::EMPTY
};
