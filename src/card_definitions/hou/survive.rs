// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ShuffleGraveyardIntoLibraryFor(PlayerSet::Each)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17514)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
