pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::KindsSharingColors {
                kinds: INSTANT_KIND,
                colors: 2,
            },
            1,
        ))],
    ),
    ..CardRules::EMPTY
};
