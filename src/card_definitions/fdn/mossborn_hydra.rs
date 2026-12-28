// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::TRAMPLE,
    enters: Counters {
        plus_one: 1,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::DoubleCounterKind {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
