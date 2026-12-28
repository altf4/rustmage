pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 3,
                toughness: 0,
            },
            Instruction::IfKicked { skip: 1 },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::LIFELINK,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
