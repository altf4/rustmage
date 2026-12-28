pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::ReturnToHand],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            })),
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Targeted,
                    filter: SacrificeFilter {
                        nonland: true,
                        tokens: Some(false),
                        ..SacrificeFilter::ANY
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Skip(2),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::draw(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
