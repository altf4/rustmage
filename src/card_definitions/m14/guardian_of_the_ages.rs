pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::CreatureAttacksYouOrPlaneswalker,
            guard: StepGuard::SourceKeyword {
                keyword: Keywords::DEFENDER,
                present: true,
            },
        },
        &[
            Instruction::RemoveKeywordsForIncarnation {
                subject: Subject::Source,
                keywords: Keywords::DEFENDER,
            },
            Instruction::GrantKeywordsForIncarnation {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
