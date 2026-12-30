pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::LifeGainedThisTurn, 1),
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
