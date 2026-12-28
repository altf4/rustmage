pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::PutCreatureCounters {
            creatures: CreatureSet::OTHER_YOURS,
            kind: CounterKind::PlusOne,
            amount: 1,
            remember: false,
        }],
    }],
    ..CardRules::EMPTY
};
