pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfEnters,
                guard: StepGuard::Expression {
                    value: StatValue::DungeonsCompleted(Some(Card::from_catalogue_id(8695))),
                    minimum: None,
                    maximum: Some(0),
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
                Instruction::VentureIntoDungeon(&[
                    Card::from_catalogue_id(8693),
                    Card::from_catalogue_id(8694),
                    Card::from_catalogue_id(8695),
                ]),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 1,
                        other: false,
                        subtype: None,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        keywords: Keywords::NONE,
                    },
                    players: PlayerSet::Opponent,
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Skip(1),
                Instruction::CreateTokens {
                    token: Card::from_catalogue_id(5258),
                    amount: 1,
                    tapped: false,
                },
            ],
        },
    ],

    ..CardRules::EMPTY
};
