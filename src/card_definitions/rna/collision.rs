pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[Instruction::Damage(6)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11328)),
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
