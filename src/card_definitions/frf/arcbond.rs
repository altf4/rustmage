pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DelayTargetEvent {
            event: DelayedTargetEvent::ReceivesDamage,
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::EventObjectDamagesOtherCreaturesAndPlayers(
            AmountValue::DamageReceivedAmount,
        )],
    )],
    ..CardRules::EMPTY
};
