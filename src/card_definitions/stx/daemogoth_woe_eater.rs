const CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    other: false,
    source_only: false,
    nonland: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: CREATURE,
                amount: 1,
                optional_skip: None,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    kinds: 0,
                    source_only: true,
                    ..CREATURE
                },
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Discard(PlayerSet::Opponent, 1),
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [0, 0, 2, 0, 1, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
