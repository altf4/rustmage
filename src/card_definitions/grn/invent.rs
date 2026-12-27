pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchTwoQualitiesToHand(&[
            SearchFilter::Kinds(8),
            SearchFilter::Kinds(4),
        ])],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11532)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
