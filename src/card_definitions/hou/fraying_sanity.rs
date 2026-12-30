pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[Instruction::Mill(
            PlayerSet::EnchantedPlayer,
            MillAmount::Amount(AmountValue::EnchantedPlayerGraveyardArrivalsThisTurn),
        )],
    )],
    ..CardRules::EMPTY
};
