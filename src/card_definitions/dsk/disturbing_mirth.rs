// Directly authored from the paired Oracle and pinned XMage sources.
const OTHER_ENCHANTMENT_OR_CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: CREATURE_KIND | ENCHANTMENT_KIND,
    ..SacrificeFilter::OTHER_CREATURE
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost::sacrifice(OTHER_ENCHANTMENT_OR_CREATURE),
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::draw(2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    kinds: 0,
                    other: false,
                    source_only: true,
                    ..OTHER_ENCHANTMENT_OR_CREATURE
                },
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ManifestDread],
        },
    ],
    ..CardRules::EMPTY
};
