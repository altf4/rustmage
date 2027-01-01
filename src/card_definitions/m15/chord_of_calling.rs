pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchCreaturesUpToChosenX(
            SearchSpec::to_battlefield(SearchFilter::Creature, 1, false),
        )],
    ),
    extras: &CardExtras {
        has_convoke: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
