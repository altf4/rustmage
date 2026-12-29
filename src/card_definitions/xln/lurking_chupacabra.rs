pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureExploresYou,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -2, -2)],
    }],
    ..CardRules::EMPTY
};
