pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersYou,
        targets: one(TargetRule::Creature),
        program: &[Instruction::grow(Subject::Targets, 2, 0)],
    }],
    ..CardRules::EMPTY
};
