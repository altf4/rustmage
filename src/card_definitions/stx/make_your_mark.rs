pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 0,
            },
            Instruction::CreateTokenWhenTargetDiesThisTurn(Card::from_catalogue_id(5472)),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 0,
            colored: [0, 0, 0, 1, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
