pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2])),
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
    )],
    ..CardRules::EMPTY
};
