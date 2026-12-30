pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(3)),
                &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
            )
        },
    ],
    ..CardRules::EMPTY
};
