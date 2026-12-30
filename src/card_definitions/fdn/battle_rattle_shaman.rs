pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::grow(Subject::Targets, 2, 0),
        ],
    }],
    ..CardRules::EMPTY
};
