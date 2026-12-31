pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Bolster(AmountValue::Fixed(2))]),
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksWithCounter(CounterKind::PlusOne),
            targets: one(TargetRule::DEFENDING_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
