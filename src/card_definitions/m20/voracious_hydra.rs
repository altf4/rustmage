pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Double the number of +1/+1 counters on Voracious Hydra",
                targets: TargetPlan::NONE,
                program: &[Instruction::DoubleCounterKind {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                }],
            },
            SpellMode {
                text: "Voracious Hydra fights target creature you don't control",
                targets: one(TargetRule::OPPOSING_CREATURE),
                program: &[Instruction::FightSource],
            },
        ])],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
