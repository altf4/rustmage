pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Puff Piece",
                targets: TargetPlan::up_to(2, TargetRule::CREATURE),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Investigative Journalism",
                targets: one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    max_mana: 2,
                    ..ObjectTarget::YOUR_GRAVEYARD
                })),
                program: &[Instruction::RETURN_TO_HAND],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
