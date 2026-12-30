pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Block,
                duration: CombatRequirementDuration::ThisTurn,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::CreatureDied,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::may_pay_life(2, 1), Instruction::draw(1)],
        ),
    ],

    ..CardRules::EMPTY
};
