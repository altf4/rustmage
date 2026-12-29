pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Each, 3)],
    }],
    ..CardRules::EMPTY
};
