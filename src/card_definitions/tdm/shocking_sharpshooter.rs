pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage(1)],
    }],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
