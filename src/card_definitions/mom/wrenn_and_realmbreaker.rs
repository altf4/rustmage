pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(LAND_KIND),
            ManaProduction::any_color(1),
        )],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::your_permanent(LAND_KIND)),
            &[Instruction::AnimateTargetsUntilNextTurn {
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: (3, 3),
                keywords: Keywords::VIGILANCE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::HASTE),
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::may_recover_milled(MilledFilter::Permanent),
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6080))],
        ),
    ],
    ..CardRules::EMPTY
};
