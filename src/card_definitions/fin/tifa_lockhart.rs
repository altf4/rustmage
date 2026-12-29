// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: TargetPlan::NONE,
        program: &[Instruction::double_power(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
