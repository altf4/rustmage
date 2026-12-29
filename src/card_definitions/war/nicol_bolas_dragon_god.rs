pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::draw(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileFromHandOrControlledPermanent,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::LoseGame(
                PlayerSet::OpponentsWithoutControlledPermanents(&[
                    ControlledPermanentFilter {
                        all_kinds: CREATURE_KIND,
                        legendary: true,
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        all_kinds: PLANESWALKER_KIND,
                        legendary: true,
                        ..ControlledPermanentFilter::ANY
                    },
                ]),
            )],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::InheritOtherPlaneswalkerLoyaltyAbilities],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
