pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::TreasureManaSpent(&TriggerCondition::SelfEnters),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::lose_life(1)],
    }],

    ..CardRules::EMPTY
};
