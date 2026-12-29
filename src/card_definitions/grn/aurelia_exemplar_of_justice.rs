pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::MENTOR,
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 2, 0),
                Instruction::IfSubjectColor {
                    subject: Subject::Targets,
                    color: ChoiceColor::Red,
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
                Instruction::IfSubjectColor {
                    subject: Subject::Targets,
                    color: ChoiceColor::White,
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::VIGILANCE,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
