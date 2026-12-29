pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(4 | 8)),
        program: &[Instruction::TopLibrary],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
