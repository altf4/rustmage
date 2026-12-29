// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[Instruction::GrantUntilEndTurn { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::ReturnDeath(
                ReturnDeathFilter::SourceWithoutCounter(CounterKind::MinusOne),
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
        },
    ],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: true,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::RemoveAnyTargetCounters],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
