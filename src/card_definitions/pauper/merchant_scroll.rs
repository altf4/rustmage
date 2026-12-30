pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::KindsSharingColors {
                kinds: INSTANT_KIND,
                colors: colors::BLUE,
            },
            1,
        ))],
    ),
    ..CardRules::EMPTY
};
