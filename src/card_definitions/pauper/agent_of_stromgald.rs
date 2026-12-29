pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Black,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
