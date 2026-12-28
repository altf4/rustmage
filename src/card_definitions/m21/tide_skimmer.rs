pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureWithKeywordAttackDeclarationAtLeast {
            keyword: Keywords::FLYING,
            minimum: 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
