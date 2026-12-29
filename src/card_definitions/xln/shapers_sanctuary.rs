// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledCreature,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
