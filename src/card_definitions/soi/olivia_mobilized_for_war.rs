pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[
            Instruction::may_discard(1, 3),
            Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::HASTE,
            },
            Instruction::AddCreatureTypes {
                subject: Subject::Entering,
                types: &["Vampire"],
            },
        ],
    )],
    ..CardRules::EMPTY
};
