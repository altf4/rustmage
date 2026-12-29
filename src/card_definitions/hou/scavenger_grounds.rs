pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: false,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                        subtype: Some("Desert"),
                        ..SacrificeFilter::ANY
                    })),
                    ..ActivationCost::mana_and_tap(generic(2))
                },
                &[Instruction::ExileGraveyard(PlayerSet::Each)],
            )
        },
    ],
    ..CardRules::EMPTY
};
