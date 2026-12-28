pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Creature),
            program: &[Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Block,
                duration: CombatRequirementDuration::ThisTurn,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::CreatureDied,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_pay_life(2, 1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
    ],

    ..CardRules::EMPTY
};
