pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: true,
                    cards_only: false,
                }),
                minimum: Some(2),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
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
            program: &[Instruction::CreateTokens {
                token: Card(6973),
                amount: 1,
                tapped: false,
            }],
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
