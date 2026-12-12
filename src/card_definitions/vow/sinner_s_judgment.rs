const UPKEEP: TriggerCondition = TriggerCondition::AtStep {
    step: TriggerStep::Upkeep,
    relation: CastRelation::You,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::Judgment,
                amount: AmountValue::Fixed(1),
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Judgment),
                minimum: 3,
                skip: 1,
            },
            Instruction::LoseGame(PlayerSet::EnchantedPlayer),
        ],
    }],
    ..CardRules::EMPTY
};
