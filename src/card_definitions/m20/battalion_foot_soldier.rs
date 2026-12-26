pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchFor {
                player: PlayerSet::Controller,
                required: false,
                spec: SearchSpec {
                    filter: SearchFilter::Name("Battalion Foot Soldier"),
                    maximum: u64::MAX,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: true,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
