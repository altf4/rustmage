pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[
            Instruction::grow(Subject::Source, 1, 2),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::MENACE,
            },
        ],
    )],
    activated: &[ActivatedAbility::saddle::<2>()],
    ..CardRules::EMPTY
};
