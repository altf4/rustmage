// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
