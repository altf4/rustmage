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
            one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::DamageTargetAndPermanents {
                target_group: 0,
                player_group: 0,
                target_amount: 1,
                permanent_amount: 1,
                kinds: CREATURE_KIND,
                excluded_kinds: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Pirate"),
            }),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::loyalty(
            -11,
            one(TargetRule::OPPONENT),
            &[
                Instruction::DestroyTargetPlayersCreaturesRememberPower(0),
                Instruction::DamagePlayerByRememberedCreaturePower,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
