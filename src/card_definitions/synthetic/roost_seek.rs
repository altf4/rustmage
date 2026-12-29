pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(3651)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
