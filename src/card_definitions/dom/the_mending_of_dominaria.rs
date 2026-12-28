pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnGraveyardToHand { kinds: 1 },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: 1,
                    optional_skip: Some(0),
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnGraveyardToHand { kinds: 1 },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: 1,
                    optional_skip: Some(0),
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnOwnedGraveyardPermanentsOfKinds(2),
                Instruction::ShuffleGraveyardIntoLibrary,
            ],
        },
    ],
    ..CardRules::EMPTY
};
