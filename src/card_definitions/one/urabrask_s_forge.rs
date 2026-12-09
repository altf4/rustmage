use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Oil,
                amount: 1,
            },
            Instruction::CreateSizedTokenThenCleanup {
                token: Card::from_catalogue_id(6679),
                power: AmountValue::SourceCounterQuantity(CounterKind::Oil),
                toughness: 1,
                cleanup: TokenCleanup::NextEndStepSacrifice,
            },
        ],
    }],
    ..CardRules::EMPTY
};
