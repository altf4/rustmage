pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[
            Instruction::grow(Subject::Source, 1, 2),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            },
        ],
    )],
    activated: &[ActivatedAbility::saddle::<3>()],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
