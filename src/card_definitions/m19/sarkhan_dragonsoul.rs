// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
                    target_amount: 0,
                    exile_if_dies: None,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(4)],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Subtype("Dragon")]),
                u64::MAX,
                false,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
