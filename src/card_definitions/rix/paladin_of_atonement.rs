pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::LostLifeLastTurn,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::Any,
                    guard: StepGuard::Always,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DeathEventToughness,
            )],
        },
    ],
    ..CardRules::EMPTY
};
