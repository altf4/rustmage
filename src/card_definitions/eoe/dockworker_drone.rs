pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    enters: Counters {
        plus_one: 1,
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
