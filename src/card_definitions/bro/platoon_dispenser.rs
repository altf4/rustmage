pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    other: true,
                    ..CountFilter::controlled(CREATURE_KIND)
                }),
                2,
            ),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(6973), 1)],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility::unearth(ManaCost {
            generic: 2,
            colored: [2, 0, 0, 0, 0, 0],
        }),
    ],
    ..CardRules::EMPTY
};
