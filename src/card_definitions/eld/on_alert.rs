pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::Untap,
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10387)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
