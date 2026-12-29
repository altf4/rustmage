// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksBattle,
        targets: TargetPlan::NONE,
        program: &[Instruction::double_power(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
