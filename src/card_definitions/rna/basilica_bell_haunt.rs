pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Discard(PlayerSet::Opponent, 1),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    }],
    ..CardRules::EMPTY
};
