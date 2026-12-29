const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(10648),
                2,
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DESTROY, Instruction::draw(1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-6),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(10649))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
