// Pinned Oracle and XMage: the life gain follows the targeted counter ability.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
