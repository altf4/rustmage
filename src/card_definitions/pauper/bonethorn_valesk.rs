pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AnyPermanentTurnedFaceUp,
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(1)],
    }],
    ..CardRules::EMPTY
};
