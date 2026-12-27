// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksWithPowerAtMost(1),
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageAttackedPlayerOrPlaneswalker(1)],
    }],
    ..CardRules::EMPTY
};
