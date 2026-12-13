pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::LifeGainedThisTurn,
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5313),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [3, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::Subtype("Angel"),
        }),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Enlightened,
                amount: 1,
            },
            Instruction::GrantKeywordsForIncarnation {
                subject: Subject::Targets,
                keywords: Keywords::CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN,
            },
        ],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
