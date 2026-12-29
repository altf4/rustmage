// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(2),
                one(TargetRule::OPPONENT),
                &[Instruction::ExileTargetLibraryUntilNonlandFreeThisTurn],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::exile_from_hand(PlayerSet::Opponent, 2)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-4),
                one(TargetRule::Union(&[
                    TargetRule::OPPONENT,
                    TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
                ])),
                &[Instruction::damage(7)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-12),
                &[Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter {
                        nonland: true,
                        ..BattlefieldFilter::OPPONENTS
                    }]),
                    BattlefieldGroupEffect::Exile,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
