pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(ActivationCost::loyalty(2), &[Instruction::gain_life(3)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::draw(1), Instruction::lose_life(1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::CREATURE),
                &[Instruction::DESTROY],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-6),
                &[Instruction::CreateEmblem(Card(5333))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
