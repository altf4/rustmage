// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            one(TargetRule::OPPONENT),
            &[Instruction::ExileTargetLibraryUntilNonlandFreeThisTurn],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::exile_from_hand(PlayerSet::Opponent, 2)],
        ),
        ActivatedAbility::loyalty(
            -4,
            one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
            ])),
            &[Instruction::damage(7)],
        ),
        ActivatedAbility::loyalty(
            -12,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    nonland: true,
                    ..BattlefieldFilter::OPPONENTS
                }]),
                BattlefieldGroupEffect::Exile,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
