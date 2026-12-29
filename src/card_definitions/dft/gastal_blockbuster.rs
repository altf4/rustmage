// Complete Oracle/XMage: sacrifice during the first resolution, then target a reflexive trigger.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::Sacrifice,
                        any: &[
                            CostMatch::Kinds(CREATURE_KIND),
                            CostMatch::Subtype("Vehicle"),
                        ],
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::opposing_permanent(ARTIFACT_KIND)),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};
