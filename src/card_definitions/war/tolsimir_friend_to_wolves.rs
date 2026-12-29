pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(11162),
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Wolf"])),
            targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::gain_life(3),
                Instruction::FightEventCreatureWithTarget(0),
            ],
        },
    ],
    ..CardRules::EMPTY
};
