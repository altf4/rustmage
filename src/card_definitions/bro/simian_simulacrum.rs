pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 2,
        }],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 2,
        colored: [0, 0, 0, 0, 2, 0],
    })],
    ..CardRules::EMPTY
};
