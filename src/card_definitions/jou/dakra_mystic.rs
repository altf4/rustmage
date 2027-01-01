pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::BLUE),
        &[
            Instruction::RevealEachLibraryTop,
            Instruction::may(2),
            Instruction::PutRememberedLibraryCardsIntoGraveyards,
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
