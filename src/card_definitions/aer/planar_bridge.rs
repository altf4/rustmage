pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(8))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Kinds(PERMANENT_KINDS),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
