pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)).with_self_sacrifice(),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Land,
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
