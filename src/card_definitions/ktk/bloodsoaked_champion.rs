pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::DeclaredAttackersThisTurn, 1),
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::ReturnSource(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
