use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Oil, 1),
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
