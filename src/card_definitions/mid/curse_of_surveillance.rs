pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Player {
                    opponent_only: false,
                },
                predicate: &TargetPredicate::OtherThanEventPlayer,
            },
            min: 0,
            max: usize::MAX,
        }),
        program: &[Instruction::DrawScaled(
            PlayerSet::Targeted,
            AmountValue::EventPlayerStat(StatValue::AttachedToPlayerWithSubtype("Curse")),
        )],
    }],
    ..CardRules::EMPTY
};
