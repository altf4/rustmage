pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Return a Ninja or Rogue to hand",
                targets: TargetPlan::Single(TargetSpec {
                    rule: TargetRule::Union(&[
                        TargetRule::Filtered {
                            base: &TargetRule::Object {
                                zone: TargetZone::Graveyard,
                                kinds: 1,
                                relation: 0,
                                other: false,
                                nonland: false,
                                tapped: false,
                                min_mana: 0,
                                max_mana: u32::MAX,
                            },
                            predicate: &TargetPredicate::Subtype("Ninja"),
                        },
                        TargetRule::Filtered {
                            base: &TargetRule::Object {
                                zone: TargetZone::Graveyard,
                                kinds: 1,
                                relation: 0,
                                other: false,
                                nonland: false,
                                tapped: false,
                                min_mana: 0,
                                max_mana: u32::MAX,
                            },
                            predicate: &TargetPredicate::Subtype("Rogue"),
                        },
                    ]),
                    min: 0,
                    max: 1,
                }),
                program: &[Instruction::ReturnToHand],
            },
            SpellMode {
                text: "Put a creature card on top of your library",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::TopLibrary],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
