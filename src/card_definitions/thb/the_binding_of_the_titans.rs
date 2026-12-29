pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(3))],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::ExileGraveTargets,
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::in_your_graveyard(1 | 2)),
            program: &[Instruction::ReturnToHand],
        },
    ],
    ..CardRules::EMPTY
};
