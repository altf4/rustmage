// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::AdditionalUpkeepsAfterCombat(
            AmountValue::DamageEventAmount,
        )],
    )],
    ..CardRules::EMPTY
};
