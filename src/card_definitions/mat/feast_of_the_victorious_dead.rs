pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            guard: StepGuard::CreatureDied,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::CreaturesDiedThisTurn)),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::DistributeCountersAmongPermanentsScaled {
                total: AmountValue::RememberedCount,
                kind: CounterKind::PlusOne,
                allow_zero: true,
                filter: BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
