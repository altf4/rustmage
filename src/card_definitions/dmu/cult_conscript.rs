pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::ControlledNonSkeletonCreatureDiedThisTurn,
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        )
    }],
    ..CardRules::EMPTY
};
