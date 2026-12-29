pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility {
            condition: TriggerCondition::SelfTrains,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Union(&[
                    TargetRule::OTHER_CREATURE,
                    TargetRule::graveyard(1, TargetRelation::Any),
                ]),
            ),
            program: &[Instruction::ExileAllTargetsLinkedToSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToBattlefield],
        },
    ],
    ..CardRules::EMPTY
};
