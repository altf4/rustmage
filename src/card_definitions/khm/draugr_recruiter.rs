pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::RETURN_TO_HAND],
        )
    }],
    ..CardRules::EMPTY
};
