pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
            targets: TargetPlan::NONE,
            program: &[Instruction::AnimateSubject {
                subject: Subject::Source,
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Additional(&["Phyrexian", "Eye"]),
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
