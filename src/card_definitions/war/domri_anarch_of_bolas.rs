pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::AddMana(ManaProduction::Choice {
                    mask: colors::RED | colors::GREEN,
                    amount: 1,
                }),
                Instruction::GrantSpellsCastUncounterableThisTurn {
                    kinds: CREATURE_KIND,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
