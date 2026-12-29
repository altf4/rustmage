pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::OpponentPoisonCounters, 3),
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            &[
                Instruction::ReturnSource(ReturnSpec::OWNER.tapped()),
                Instruction::lose_life(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
