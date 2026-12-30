pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::DEATHTOUCH,
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Source,
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};
