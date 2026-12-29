// Pinned Oracle and XMage: any other creature death, limited to one trigger per turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDeparture(
            DepartureRule::OTHER_CREATURE_DIES,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
