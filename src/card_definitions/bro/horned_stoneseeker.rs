pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter {
                    subtype: Some("Powerstone"),
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        },
    ],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
