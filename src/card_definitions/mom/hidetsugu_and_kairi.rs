pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 3),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::HandToTop,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 2,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::LoseLifeScaled(
                    PlayerSet::Targeted,
                    AmountValue::RememberedExileManaValue,
                ),
                Instruction::IfRememberedExileCardKind {
                    kinds: 4 | 8,
                    skip: 1,
                },
                Instruction::CastRememberedExileFree,
            ],
        },
    ],
    ..CardRules::EMPTY
};
