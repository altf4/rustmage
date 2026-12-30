pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::permanent(
            ARTIFACT_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    keywords: Keywords::FLASH,

    ..CardRules::EMPTY
};
