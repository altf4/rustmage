// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: one(object(0)),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
