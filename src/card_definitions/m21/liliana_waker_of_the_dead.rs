const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::DiscardEachOrOpponentLosesLife(3)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
                power: -1,
                toughness: -1,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(9844))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
