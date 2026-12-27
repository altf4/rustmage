pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::SearchFor {
                    player: PlayerSet::Controller,
                    required: false,
                    spec: SearchSpec {
                        filter: SearchFilter::Subtype("Pirate"),
                        maximum: 1,
                        destination: SearchDestination::Top,
                        tapped: false,
                        reveal: true,
                    },
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherSubtypeEntersYou("Pirate"),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(PlayerSet::Opponent, 1)],
        },
    ],
    ..CardRules::EMPTY
};
