pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchKindsUpToChosenX(
            SearchSpec::to_battlefield(SearchFilter::Kinds(ARTIFACT_KIND), 1, false),
        )],
    ),
    extras: &CardExtras {
        has_improvise: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
