const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensThenCleanup {
            token: Card(6978),
            amount: AmountValue::Fixed(1),
            attacking: false,
            cleanup: rustmage_core::engine::temporary_tokens::TokenCleanup::NextEndStepSacrifice,
        }],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::CreaturesDiedThisTurn,
            minimum: 5,
        },
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: false,
        })],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
