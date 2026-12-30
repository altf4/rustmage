// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::OwnedByController,
            },
        ),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17486)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
