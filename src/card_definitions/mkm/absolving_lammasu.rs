pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::UnsuspectCreatures {
            filter: CreatureFilter::ANY,
        }]),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::gain_life(3),
                Instruction::Suspect {
                    subject: Subject::Targets,
                },
            ],
        },
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
