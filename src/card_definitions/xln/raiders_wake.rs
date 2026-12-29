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
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::Discard(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
