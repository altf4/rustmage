pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    keywords: Keywords::INDESTRUCTIBLE,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(5)),
            &[Instruction::AddMana(ManaProduction::Combination {
                mask: colors::ALL,
                amount: 5,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
