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
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
        ActivatedAbility::loyalty(-3, one(TargetRule::CREATURE), &[Instruction::damage(4)]),
        ActivatedAbility::loyalty(
            -10,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::DamageTargetAndPermanents {
                target_group: 0,
                player_group: 0,
                target_amount: 6,
                permanent_amount: 6,
                kinds: CREATURE_KIND,
                excluded_kinds: 0,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
