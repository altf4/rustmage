pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: one(object(3)),
        program: &[Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
