pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::EmbalmOrEternalizeCreature,
                    maximum: 1,
                    destination: SearchDestination::Graveyard,
                    tapped: false,
                    reveal: false,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::ActivatedEmbalmOrEternalize,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
