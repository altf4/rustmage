pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(4 | 8)),
        program: &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 2,
            },
            Instruction::May { skip: 1 },
            Instruction::TopLibrary,
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 20,
                skip: 1,
            },
            Instruction::ReturnToHand,
        ],
    }],

    ..CardRules::EMPTY
};
