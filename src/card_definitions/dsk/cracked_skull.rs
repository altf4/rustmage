pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::LookTargetHandMayDiscardNonland],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::AttachedCreatureDamaged,
            &[Instruction::destroy_permanent(Subject::DamageRecipient)],
        ),
    ],
    ..CardRules::EMPTY
};
