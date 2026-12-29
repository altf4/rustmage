// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Source,
            subject: Subject::Targets,
        }],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        x_entry_counters: true,
        warp: Some(&WarpSpec {
            x_symbols: 1,
            ..WarpSpec::fixed(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
