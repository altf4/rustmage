// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(17203),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(object(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
            &[
                Instruction::DESTROY,
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
            ],
        ),
        ActivatedAbility::loyalty(
            -10,
            one(TargetRule::PLAYER),
            &[Instruction::SetPlayersLife {
                players: PlayerSet::Targeted,
                value: ResolvedStatValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
