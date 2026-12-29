pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: one(TargetRule::permanent(16, TargetRelation::DamagedPlayer)),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    keywords: Keywords::FLASH,

    ..CardRules::EMPTY
};
