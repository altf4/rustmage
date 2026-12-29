// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::surveil(2)]),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::up_to(2, TargetRule::PLAYER),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        ),
        ActivatedAbility::loyalty(
            -7,
            one(TargetRule::OPPONENT),
            &[Instruction::FlipCoinsSkipTurns { coins: 5 }],
        ),
    ],
    ..CardRules::EMPTY
};
