pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(
            PlayerSet::EnchantedPlayer,
            MillAmount::Amount(AmountValue::EnchantedPlayerGraveyardArrivalsThisTurn),
        )],
    }],
    ..CardRules::EMPTY
};
