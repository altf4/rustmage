// Adventure spell of Horned Loch-Whale, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2073)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
