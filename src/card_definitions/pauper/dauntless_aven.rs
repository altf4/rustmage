pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
