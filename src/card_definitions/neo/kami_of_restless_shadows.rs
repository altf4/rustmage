pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Return a Ninja or Rogue to hand",
                targets: TargetPlan::up_to(
                    1,
                    TargetRule::Union(&[
                        TargetRule::Filtered {
                            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                            predicate: &TargetPredicate::Subtype("Ninja"),
                        },
                        TargetRule::Filtered {
                            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                            predicate: &TargetPredicate::Subtype("Rogue"),
                        },
                    ]),
                ),
                program: &[Instruction::RETURN_TO_HAND],
            },
            SpellMode {
                text: "Put a creature card on top of your library",
                targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                program: &[Instruction::TopLibrary],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
