pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::LookAtLibraryTops(PlayerSet::Controller),
                    Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
                    Instruction::RevealTopToHandLoseManaValue(PlayerSet::Controller),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::create_tokens(Card::from_catalogue_id(7802), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-7),
                one(TargetRule::Any),
                &[Instruction::damage(13), Instruction::gain_life(13)],
            )
        },
    ],
    ..CardRules::EMPTY
};
