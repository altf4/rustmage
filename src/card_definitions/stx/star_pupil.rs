pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Source,
            subject: Subject::Targets,
        }],
    }],
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};
