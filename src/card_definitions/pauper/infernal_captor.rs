pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Exploit],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(object(1 | 16)),
            program: &[
                Instruction::GainControlUntilEndTurn,
                Instruction::Untap(Subject::Targets),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
