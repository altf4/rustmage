pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
                kinds: ARTIFACT_KIND,
                relation: CastRelation::You,
                ..DepartureRule::ANY
            }),
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(7505), 1)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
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
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
