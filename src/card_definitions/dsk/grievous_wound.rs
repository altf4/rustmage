pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedPlayerDamaged,
        &[Instruction::LoseLifeFraction {
            players: PlayerSet::DamagedPlayer,
            fraction: LifeFraction::HalfRoundedUp,
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EnchantedPlayerCantGainLife],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
