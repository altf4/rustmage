// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlocksByPowerThisTurn {
            players: PlayerSet::Opponent,
            maximum: AmountValue::Stat(StatValue::ControlledPermanentCounters {
                kinds: CREATURE_KIND,
                kind: CounterKind::PlusOne,
            }),
        }],
    }],
    ..CardRules::EMPTY
};
