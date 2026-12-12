pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Discard,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter {
                        kinds: 0,
                        other: false,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Skip(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter {
                        kinds: 1,
                        other: false,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Discard,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter {
                        kinds: 0,
                        other: false,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Skip(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter {
                        kinds: 1,
                        other: false,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
