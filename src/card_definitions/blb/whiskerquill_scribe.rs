// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstTargetedByController,
        &Instruction::may_discard_to_draw(1, 1),
    )],
    ..CardRules::EMPTY
};
