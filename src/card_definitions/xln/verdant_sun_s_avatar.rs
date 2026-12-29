// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_CREATURE_ENTERS,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::EnteringCreatureToughness,
        )],
    )],
    ..CardRules::EMPTY
};
