pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Choose no mode",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Destroy target artifact an opponent controls",
                    targets: one(TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 16,
                        relation: 1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    }),
                    program: &[Instruction::Destroy],
                },
                SpellMode {
                    text: "Fight target Zombie an opponent controls",
                    targets: one(TargetRule::Filtered {
                        base: &TargetRule::Object {
                            zone: TargetZone::Battlefield,
                            kinds: 0,
                            relation: 1,
                            other: false,
                            nonland: false,
                            tapped: false,
                            min_mana: 0,
                            max_mana: u32::MAX,
                        },
                        predicate: &TargetPredicate::Subtype("Zombie"),
                    }),
                    program: &[Instruction::FightSource],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
