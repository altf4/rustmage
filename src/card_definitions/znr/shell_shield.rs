pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 0,
                toughness: 3,
            },
            Instruction::IfKicked { skip: 1 },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(generic(1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
