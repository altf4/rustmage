pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_END_STEP,
            guard: StepGuard::CreatureDied,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::CreaturesDiedThisTurn)),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::PlusOne,
                    filter: BattlefieldFilter::YOUR_CREATURE,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::RememberedCount,
                optional_skip: Some(0),
            },
        ],
    }],
    ..CardRules::EMPTY
};
