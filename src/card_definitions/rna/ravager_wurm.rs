const NONMANA_LAND: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 2,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::HasNonmanaActivatedAbility,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::RIOT,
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
                    text: "Fight another player's creature",
                    targets: one(TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1,
                        relation: 1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    }),
                    program: &[Instruction::FightSource],
                },
                SpellMode {
                    text: "Destroy a land with a nonmana activation",
                    targets: one(NONMANA_LAND),
                    program: &[Instruction::Destroy],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
