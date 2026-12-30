// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::DamageAttackedPlayerOrPlaneswalker(1)],
    )],
    ..CardRules::EMPTY
};
