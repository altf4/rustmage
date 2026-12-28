// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RequireAllBlockersForTargets { group: 0 }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17667)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
