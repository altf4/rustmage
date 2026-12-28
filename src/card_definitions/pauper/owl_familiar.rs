pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::draw(1), Instruction::discard(1)],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
