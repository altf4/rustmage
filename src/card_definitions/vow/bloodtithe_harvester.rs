pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: true,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Tokens(CountFilter {
                subtype: Some("Blood"),
                ..CountFilter::controlled(0)
            })),
            power: -2,
            toughness: -2,
        }],
    }],
    ..CardRules::EMPTY
};
