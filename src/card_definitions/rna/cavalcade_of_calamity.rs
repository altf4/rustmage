// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacksWithPowerAtMost(1),
        &[Instruction::DamageAttackedPlayerOrPlaneswalker(1)],
    )],
    ..CardRules::EMPTY
};
