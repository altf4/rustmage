// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(
                PlayerSet::Controller,
                MillAmount::Amount(AmountValue::DamageEventAmount),
            ),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::KindsOrLegendary(ENCHANTMENT_KIND),
                count: MilledCount::AnyNumber,
                destination: MilledDestination::HandAndCount,
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
