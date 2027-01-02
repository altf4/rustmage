pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RequireAllBlockersForTargets { group: 0 }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19965)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
