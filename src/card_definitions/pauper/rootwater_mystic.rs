pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        one(TargetRule::PLAYER),
        &[Instruction::LookAtLibraryTops(PlayerSet::Targeted)],
    )],
    ..CardRules::EMPTY
};
