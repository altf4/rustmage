pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageAttachedPermanent(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageAttachedPermanent(4)],
        },
    ],

    ..CardRules::EMPTY
};
