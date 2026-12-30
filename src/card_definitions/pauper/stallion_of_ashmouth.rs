pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::grow(Subject::Source, 1, 1)],
        )
    }],
    ..CardRules::EMPTY
};
