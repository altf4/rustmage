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
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5318),
                amount: 2,
                tapped: false,
            },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5236),
                amount: 2,
                tapped: false,
            },
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5236),
                amount: 3,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
