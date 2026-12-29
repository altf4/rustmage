pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::HEXPROOF,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            2,
        )],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
