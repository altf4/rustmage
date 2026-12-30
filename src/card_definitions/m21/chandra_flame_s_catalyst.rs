pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::damage_players(PlayerSet::Opponent, 3)],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
                predicate: &TargetPredicate::Colors(colors::RED),
            }),
            &[Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: true,
            }],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::draw(7),
                Instruction::GrantFreeHandCastThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
