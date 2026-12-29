// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Skewer, 1),
            Instruction::RememberCount(AmountValue::SourceCounterQuantity(CounterKind::Skewer)),
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::ExileTopPlay {
                player: PlayerSet::Controller,
                amount: AmountValue::RememberedCount,
                next_turn: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
