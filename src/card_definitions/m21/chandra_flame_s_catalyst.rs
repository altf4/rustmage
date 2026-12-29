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
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::damage_players(PlayerSet::Opponent, 3)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
                predicate: &TargetPredicate::Colors(colors::RED),
            }),
            program: &[Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: true,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
            program: &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::draw(7),
                Instruction::GrantFreeHandCastThisTurn,
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
