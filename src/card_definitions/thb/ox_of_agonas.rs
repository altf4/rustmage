pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    }],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 2, 0, 0],
            },
            8,
        )),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 1,
                otherwise: 0,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
