pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 2,
            toughness: 0,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10499)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
