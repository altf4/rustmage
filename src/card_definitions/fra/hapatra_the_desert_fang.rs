// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::MinusOne,
            amount: AmountValue::Stat(StatValue::GreatestManaValue(
                CountFilter::in_your_graveyard(0),
            )),
        }],
    }],
    ..CardRules::EMPTY
};
