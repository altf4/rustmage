pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayRevealHandSubtype {
                subtype: "Dinosaur",
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            colored: [2, 0, 0, 0, 0, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::SearchRequired(SearchSpec {
            filter: SearchFilter::Subtype("Dinosaur"),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
        targets: TargetPlan::NONE,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
