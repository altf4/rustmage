pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Angel"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Angel"],
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
        },
    ],
    ..CardRules::EMPTY
};
