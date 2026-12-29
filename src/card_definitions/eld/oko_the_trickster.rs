const TEN: ResolvedStatValue = ResolvedStatValue::Stat(StatValue::Fixed(10));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::CopyTargetOntoSourceUntilEnd(&CopyExceptions::NONE),
                Instruction::PreventDamageToSourceThisTurn,
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::SetPermanentGroupBaseStats {
                    filters: &[BattlefieldFilter::YOUR_CREATURE],
                    exclude_source: false,
                    power: Some(TEN),
                    toughness: Some(TEN),
                },
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
