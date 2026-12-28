// The Adventure face of The Arkenstone; full Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Legendary]),
            1,
        ))],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4420)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
