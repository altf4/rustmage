pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            false,
        ))],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10510)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
