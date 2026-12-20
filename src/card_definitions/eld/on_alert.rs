pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::Untap,
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10387)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
