// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSpellDamagesSoleCreatureTarget,
        &[Instruction::DamagePlayers(
            PlayerSet::Opponent,
            AmountValue::DamageEventAmount,
        )],
    )],
    ..CardRules::EMPTY
};
