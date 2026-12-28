pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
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
