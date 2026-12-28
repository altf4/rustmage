pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Discarded {
                relation: CastRelation::Opponent,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(2),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Attacked,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::Discard(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
