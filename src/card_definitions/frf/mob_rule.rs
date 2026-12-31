pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Gain control of creatures with power 4 or greater",
            &[Instruction::TakeCreaturesWithPowerAtLeastUntilEndTurn(4)],
        ),
        SpellMode::untargeted(
            "Gain control of creatures with power 3 or less",
            &[Instruction::TakeCreaturesWithPowerAtMostUntilEndTurn(3)],
        ),
    ]),
    ..CardRules::EMPTY
};
