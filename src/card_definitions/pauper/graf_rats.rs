const PAIR: MeldPair = MeldPair {
    source: Card(16542),
    partner: Card(16547),
    combined: Card(16564),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            guard: StepGuard::OwnSourceAndNamedCreature(PAIR.partner),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MeldIfOwned(
            PAIR,
            MeldCondition::OwnedPair(rustmage_core::PermanentType::Creature),
        )],
    }],
    ..CardRules::EMPTY
};
