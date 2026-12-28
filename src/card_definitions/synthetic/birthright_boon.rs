// Adventure spell of Kellan, the Fae-Blooded, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[
                SearchFilter::Subtype("Aura"),
                SearchFilter::Subtype("Equipment"),
            ]),
            1,
        ))],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2342)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
