pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
                kinds: 16,
                excluded_kinds: 0,
                subtype: None,
                keywords: Keywords::NONE,
                relation: CastRelation::You,
                subject: DepartureSubject::Any,
                destinations: &[],
                nontoken: false,
                modified: false,
                face_down: false,
                counters: DepartureCounters::Unrestricted,
                minimum_power: None,
            }),
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(7505),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 16,
                    subtype: None,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DamagePlayers(PlayerSet::Opponent, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
