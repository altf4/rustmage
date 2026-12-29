const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::CreateTokensThenCleanup {
            token: Card(6978),
            amount: AmountValue::Fixed(1),
            attacking: false,
            cleanup: rustmage_core::engine::temporary_tokens::TokenCleanup::NextEndStepSacrifice,
        }],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CreaturesDiedThisTurn, 5),
        cost: ActivationCost::TAP,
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
