pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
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
