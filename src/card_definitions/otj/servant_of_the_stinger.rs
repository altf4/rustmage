pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::CommittedCrimeThisTurn,
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::search(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
