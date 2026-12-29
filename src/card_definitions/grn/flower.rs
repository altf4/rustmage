// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Forest"),
                    SearchFilter::Subtype("Plains"),
                ]),
            ]),
            1,
        ))],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11590)),
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
