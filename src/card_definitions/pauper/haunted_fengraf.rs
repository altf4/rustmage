pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::ReturnRandomMatchingGraveyardCardToHand(
                CastFilter::Creature,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
