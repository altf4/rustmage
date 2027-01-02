pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -6, 0)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20036)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
