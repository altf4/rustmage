pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black])),
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 20,
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 20,
                skip: 1,
            },
            Instruction::gain_life(2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5302), 2),
        ],
    )],

    ..CardRules::EMPTY
};
