pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 2,
            toughness: 2,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11465)),
        cost_alternatives: &[ManaCost {
            generic: 0,
            colored: [1, 0, 0, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
