pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card::from_catalogue_id(5258),
                tapped: false,
                amount: AmountValue::ChosenX,
            },
            Instruction::RememberCount(AmountValue::TargetPlayerStat {
                group: 0,
                value: StatValue::Count(CountFilter {
                    subtype: Some("Zombie"),
                    ..CountFilter::controlled(0)
                }),
            }),
            Instruction::SelectGroup(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
