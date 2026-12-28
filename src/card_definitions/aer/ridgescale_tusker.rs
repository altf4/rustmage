// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCreatureCounters {
            creatures: CreatureSet::OTHER_YOURS,
            kind: CounterKind::PlusOne,
            amount: 1,
            remember: false,
        }],
    }],
    ..CardRules::EMPTY
};
