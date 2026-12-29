// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::may(3),
                Instruction::grow(Subject::Targets, 2, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
                Instruction::ScheduleNextEndStepWithTargets { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeDelayedBattlefieldObjectsAtMostManaValue(u64::MAX)],
        },
    ],
    ..CardRules::EMPTY
};
