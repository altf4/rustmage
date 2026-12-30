pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Attached,
            combat_only: false,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::permanent(
            CREATURE_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::RETURN_TO_HAND],
    }],

    ..CardRules::EMPTY
};
