pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 2,
            },
            Instruction::Scry(2),
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 2,
            },
            Instruction::Scry(3),
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    ),

    ..CardRules::EMPTY
};
