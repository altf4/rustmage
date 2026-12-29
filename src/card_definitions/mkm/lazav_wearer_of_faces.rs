pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::ExileGraveTargetsLinked,
                Instruction::create_tokens(Card(5296), 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    subtype: Some("Clue"),
                    ..SacrificeFilter::ANY
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::MayCopyLinkedExiledCreatureUntilEndOfTurn],
        },
    ],
    ..CardRules::EMPTY
};
