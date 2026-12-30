// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::ChooseAmountToMoveCountersFromSource(
            CounterKind::PlusOne,
        )],
    }],
    ..CardRules::EMPTY
};
