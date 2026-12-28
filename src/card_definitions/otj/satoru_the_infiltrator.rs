pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreaturesEnterYouWithoutManaSpent,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
