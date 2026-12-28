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
            condition: TriggerCondition::SubtypeEntersYou("Wolf"),
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            }),
            program: &[
                Instruction::GainLife(PlayerSet::Controller, 3),
                Instruction::FightEventCreatureWithTarget(0),
            ],
        },
    ],
    ..CardRules::EMPTY
};
