pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouRolledDice,
        &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING.union(Keywords::MENACE),
            },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: i64::MAX,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],

    ..CardRules::EMPTY
};
