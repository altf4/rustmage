// Direct typed rules from the pinned Oracle and XMage sources.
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
                ActivationCost::loyalty(3),
                &[
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                        players: PlayerSet::Opponent,
                        filter: SacrificeFilter {
                            nonland: true,
                            ..SacrificeFilter::ANY
                        },
                        amount: AmountValue::Fixed(1),
                        optional_skip: Some(1),
                    },
                    Instruction::Skip(1),
                    Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::CREATURE),
                &[Instruction::DESTROY, Instruction::draw(1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-11),
                &[
                    Instruction::damage_players(PlayerSet::Opponent, 7),
                    Instruction::draw(7),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
