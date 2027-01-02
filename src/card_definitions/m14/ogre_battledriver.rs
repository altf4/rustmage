pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::kinds(CREATURE_KIND)),
        &[
            Instruction::grow(Subject::Entering, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::HASTE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
