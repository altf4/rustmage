const ACTIVATION: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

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
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::your_permanent(LAND_KIND)),
            program: &[Instruction::AnimateTargetsUntilNextTurn {
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: (3, 3),
                keywords: Keywords::VIGILANCE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::HASTE),
            }],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            program: &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::may_recover_milled(MilledFilter::Permanent),
            ],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(6080))],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
