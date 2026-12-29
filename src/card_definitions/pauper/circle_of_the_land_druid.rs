pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::in_your_graveyard(2)),
            program: &[Instruction::ReturnToHand],
        },
    ],
    ..CardRules::EMPTY
};
