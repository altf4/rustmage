const GRAVE_CARD: TargetRule = TargetRule::graveyard(0, TargetRelation::Any);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(
                2,
                TargetRule::Grouped {
                    base: &GRAVE_CARD,
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            &[
                Instruction::exile_counted(CREATURE_KIND),
                Instruction::if_any_counted(1),
                Instruction::gain_life(2),
            ],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::Object(ObjectTarget {
                nonland: true,
                max_mana: 1,
                ..ObjectTarget::ANY
            })),
            &[Instruction::EXILE],
        ),
        ActivatedAbility::loyalty(
            -5,
            one(TargetRule::PLAYER),
            &[
                Instruction::RememberCount(AmountValue::TargetPlayerStat {
                    group: 0,
                    value: StatValue::Count(CountFilter::exile(CastRelation::You, 0)),
                }),
                Instruction::damage_amount(AmountValue::MovedCount),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
