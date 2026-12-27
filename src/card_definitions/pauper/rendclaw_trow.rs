pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::WITHER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounter(
            CounterKind::MinusOne,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 1, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
