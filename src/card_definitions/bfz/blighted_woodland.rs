pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
                .with_self_sacrifice(),
            &[Instruction::search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 2,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: false,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
