pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::SacrificeDiscardOrLoseLife {
            player: PlayerSet::EventPlayer,
            repetitions: AmountValue::Fixed(1),
            life: 3,
            exclude_target: false,
        }],
    )],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
