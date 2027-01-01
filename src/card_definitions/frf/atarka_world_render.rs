pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Dragon",
            exclude: false,
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Event,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
