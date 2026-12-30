pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchTwoQualitiesToHand(&[
            SearchFilter::Kinds(INSTANT_KIND),
            SearchFilter::Kinds(SORCERY_KIND),
        ])],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11532)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
