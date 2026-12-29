pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL),
        program: &[
            Instruction::May { skip: 2 },
            Instruction::ReturnToHand,
            Instruction::scry(2),
        ],
    }],
    ..CardRules::EMPTY
};
