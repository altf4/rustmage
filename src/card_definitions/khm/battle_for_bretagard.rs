pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(9295), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5310), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::CopyDifferentNamedPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    tokens: Some(true),
                    ..SacrificeFilter::ARTIFACT_OR_CREATURE
                },
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            }],
        },
    ],
    ..CardRules::EMPTY
};
