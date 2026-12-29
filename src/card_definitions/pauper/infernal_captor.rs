pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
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
