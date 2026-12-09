pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateAttackingSourceCopyWithCounters(
            CounterKind::PlusOne,
        )],
    }],
    ..CardRules::EMPTY
};
