// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
