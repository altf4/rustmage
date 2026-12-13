pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::ReturnEventPermanentToHand,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureCombatDamagePlayerCohort,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],

    ..CardRules::EMPTY
};
