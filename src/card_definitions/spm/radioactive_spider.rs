pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[
                    SearchFilter::Subtype("Spider"),
                    SearchFilter::Subtype("Hero"),
                ]),
                1,
            ))],
        )
    }],
    keywords: Keywords::REACH.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
