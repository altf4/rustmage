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
            Instruction::draw(2),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 2,
            },
            Instruction::scry(2),
            Instruction::draw(2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 2,
            },
            Instruction::scry(3),
            Instruction::draw(3),
        ],
    ),

    ..CardRules::EMPTY
};
