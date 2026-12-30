pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::ward::<3>()],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AnyOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Desert"),
                    ]),
                    1,
                )),
                Instruction::gain_life(3),
            ],
        )
    }],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
