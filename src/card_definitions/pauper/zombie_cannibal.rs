pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: one(TargetRule::graveyard(0, TargetRelation::DamagedPlayer)),
        program: &[Instruction::May { skip: 1 }, Instruction::Exile],
    }],
    ..CardRules::EMPTY
};
