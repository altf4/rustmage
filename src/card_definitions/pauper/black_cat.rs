pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::DiscardRandom(PlayerSet::Targeted, 1)],
    }],
    ..CardRules::EMPTY
};
