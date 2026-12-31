pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::all_targets(
            TargetMove::HandProhibitNameUntilNextTurn,
        )],
    }],
    ..CardRules::EMPTY
};
