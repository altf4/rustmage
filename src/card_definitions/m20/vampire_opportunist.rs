const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Black])),
        program: &[Instruction::lose_and_gain_life(2)],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
