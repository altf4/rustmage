pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    ..CardRules::EMPTY
};
