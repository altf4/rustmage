pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[ResolutionCost {
                        mana: ManaCost {
                            generic: 1,
                            colored: [0; 6],
                        },
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost::DISCARD,
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::DiscardedOneOrMoreExcludingKinds {
                relation: CastRelation::You,
                excluded: LAND_KIND,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileDiscardBatchForCast,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            }],
        },
    ],
    ..CardRules::EMPTY
};
