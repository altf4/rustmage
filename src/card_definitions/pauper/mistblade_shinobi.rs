pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: one(TargetRule::permanent(1, TargetRelation::DamagedPlayer)),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 0,
        colored: [0, 1, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
