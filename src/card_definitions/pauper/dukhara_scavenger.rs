pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(1 | 16)),
        program: &[Instruction::May { skip: 1 }, Instruction::TopLibrary],
    }],
    ..CardRules::EMPTY
};
