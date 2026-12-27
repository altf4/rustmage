pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::DefendingCreature),
        program: &[Instruction::Tap],
    }],
    ..CardRules::EMPTY
};
