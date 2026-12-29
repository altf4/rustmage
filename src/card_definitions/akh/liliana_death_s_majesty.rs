// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
                    Instruction::mill(PlayerSet::Controller, 2),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                &[Instruction::ReturnGraveyardTargetsWithCharacteristics(
                    CharacteristicAddition {
                        card_types: 0,
                        creature_types: &["Zombie"],
                        colors: colors::BLACK,
                        duration: AnimationDuration::Permanent,
                    },
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::DestroyCreaturesWithoutSubtype("Zombie")],
            )
        },
    ],
    ..CardRules::EMPTY
};
