pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Land,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
