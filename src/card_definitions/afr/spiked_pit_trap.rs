pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 20,
                skip: 1,
            },
            Instruction::damage(5),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 20,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
        ],
    )],
    ..CardRules::EMPTY
};
