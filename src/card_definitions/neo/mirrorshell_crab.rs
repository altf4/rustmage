pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: generic(3),
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Union(&[TargetRule::Spell, TargetRule::Ability])),
        program: &[Instruction::CounterUnlessPay {
            cost: generic(3),
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
