// Pinned XMage: basic land or Planet search enters tapped; Beam me up uses its own cost.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Planet")]),
            1,
            true,
        ))],
    ),
    extras: &CardExtras {
        beam_me_up_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
