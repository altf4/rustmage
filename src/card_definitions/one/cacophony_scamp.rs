pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 0,
                        nonland: false,
                        other: false,
                        keywords: Keywords::NONE,
                        source_only: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Proliferate(AmountValue::Fixed(1)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::DamageScaled(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};
