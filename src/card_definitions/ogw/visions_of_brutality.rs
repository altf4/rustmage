pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_BLOCK],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedDealtDamage,
        &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::DamageEventAmount,
        )],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
