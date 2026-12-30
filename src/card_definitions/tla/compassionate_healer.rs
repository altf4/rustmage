// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::gain_life(1), Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
