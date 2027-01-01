pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
