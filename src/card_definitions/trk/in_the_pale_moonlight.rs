// Pinned XMage Saga chapters: the third creates Romulans only after an actual optional sacrifice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::CREATURE
                },
                amount: 1,
                optional_skip: None,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5296), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::create_tokens(Card(6012), 2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
