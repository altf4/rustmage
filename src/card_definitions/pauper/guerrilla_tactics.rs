pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(2)]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDiscardedByOpponentEffect,
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(4)],
    }],
    ..CardRules::EMPTY
};
