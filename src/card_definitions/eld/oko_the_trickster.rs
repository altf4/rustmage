const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
const TEN: ResolvedStatValue = ResolvedStatValue::Stat(StatValue::Fixed(10));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::CopyTargetOntoSourceUntilEnd(&CopyExceptions::NONE),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[
                Instruction::SetPermanentGroupBaseStats {
                    filters: &[BattlefieldFilter::YOUR_CREATURE],
                    exclude_source: false,
                    power: Some(TEN),
                    toughness: Some(TEN),
                },
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
