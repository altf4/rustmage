pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],

    ..CardRules::EMPTY
};
