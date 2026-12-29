// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &Instruction::may_discard_to_draw(1, 1),
    )],
    ..CardRules::EMPTY
};
