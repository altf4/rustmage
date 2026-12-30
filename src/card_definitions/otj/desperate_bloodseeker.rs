pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::mill(PlayerSet::Targeted, 2)],
    }],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
