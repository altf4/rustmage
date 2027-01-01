const COST: ActivationCost = ActivationCost::mana(ManaCost::with_symbols(
    0,
    &[ChoiceColor::Black, ChoiceColor::Green],
));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(COST, &[Instruction::grow(Subject::Source, 2, 2)]),
        ActivatedAbility::untargeted(COST, &[Instruction::Regenerate(Subject::Source)]),
    ],
    ..CardRules::EMPTY
};
