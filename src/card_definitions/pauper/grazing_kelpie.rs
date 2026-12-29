pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounter(
            CounterKind::MinusOne,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        cost: ActivationCost {
            generic: 0,
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            alternatives: &[ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 0, 0],
            }],
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::BottomLibrary],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 3,
            colored: [0, 1, 0, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
