pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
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
                        filter: SearchFilter::Subtype("Dinosaur"),
                        maximum: 1,
                        destination: SearchDestination::Top,
                        tapped: false,
                        reveal: true,
                    },
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SubtypeEntersYou("Dinosaur"),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::DamageBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    players: None,
                    amount: 1,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
