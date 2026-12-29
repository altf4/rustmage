const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
const DEMONS: CountFilter = CountFilter {
    subtype: Some("Demon"),
    ..CountFilter::controlled(0)
};
const DEVILS: CountFilter = CountFilter {
    subtype: Some("Devil"),
    ..DEMONS
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 2,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Sum(&[
                        AmountValue::Stat(StatValue::Count(DEMONS)),
                        AmountValue::Stat(StatValue::Count(DEVILS)),
                    ]),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::gain_life(2),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            program: &[Instruction::create_tokens(Card::from_catalogue_id(7236), 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(7)),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(7)),
            ],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        casualty: Some(CasualtySpec::VariableNonlegendaryLoyalty),
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
