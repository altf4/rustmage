pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(
            PlayerSet::EventObjectController,
            AmountValue::DamageReceivedAmount,
        )],
    }],

    ..CardRules::EMPTY
};
