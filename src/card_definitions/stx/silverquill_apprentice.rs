pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: one(TargetRule::Creature),
        program: &[Instruction::grow(Subject::Targets, 1, 0)],
    }],
    ..CardRules::EMPTY
};
