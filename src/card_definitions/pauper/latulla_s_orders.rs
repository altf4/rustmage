pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: one(TargetRule::DamagedPlayerPermanent { kinds: 16 }),
        program: &[Instruction::May { skip: 1 }, Instruction::Destroy],
    }],
    keywords: Keywords::FLASH,

    ..CardRules::EMPTY
};
