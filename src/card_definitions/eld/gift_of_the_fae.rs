pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10364)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
