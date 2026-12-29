pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
            &[Instruction::AnimateSubject {
                subject: Subject::Source,
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Additional(&["Phyrexian", "Eye"]),
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};
