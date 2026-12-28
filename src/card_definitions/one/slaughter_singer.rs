pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledToxicCreatureAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Entering, 1, 1)],
    }],
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
