pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::DamageAttachedPermanent(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::DamageAttachedPermanent(4)],
        ),
    ],

    ..CardRules::EMPTY
};
