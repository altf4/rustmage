pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: one(TargetRule::in_your_graveyard(1)),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],

    ..CardRules::EMPTY
};
