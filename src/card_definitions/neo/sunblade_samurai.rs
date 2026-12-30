pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    1,
                )),
                Instruction::gain_life(2),
            ],
        )
    }],
    ..CardRules::EMPTY
};
