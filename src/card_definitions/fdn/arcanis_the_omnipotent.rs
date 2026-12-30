pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[
        ActivatedAbility::tap(&[Instruction::draw(3)]),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    ..CardRules::EMPTY
};
