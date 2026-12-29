const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        program: &[Instruction::grow(Subject::Source, 1, 1)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
