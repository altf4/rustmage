pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::mill(PlayerSet::Targeted, 2),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
