pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                3,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            program: &[Instruction::ReturnGraveyardTargetsWithCreatureTypes(&[
                "Phyrexian",
            ])],
        },
    ],
    ..CardRules::EMPTY
};
