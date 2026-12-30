pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantKeywordsUntilNextTurn {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::DrawIfTargetLegendaryKind(1),
        ],
    }],
    ..CardRules::EMPTY
};
