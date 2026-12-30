pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledSpellsTargetingEnchantedPlayerReduction(1)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
