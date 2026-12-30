pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(8)),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Kinds(PERMANENT_KINDS),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
