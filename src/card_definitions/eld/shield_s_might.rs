pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10520)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
