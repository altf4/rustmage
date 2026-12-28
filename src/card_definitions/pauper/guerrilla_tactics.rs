pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(2)]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDiscardedByOpponentEffect,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(4)],
    }],
    ..CardRules::EMPTY
};
