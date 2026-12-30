pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Explore(Subject::Targets)],
    }],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
