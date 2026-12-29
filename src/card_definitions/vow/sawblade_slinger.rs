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
                    targets: one(TargetRule::opposing_permanent(16)),
                    program: &[Instruction::DESTROY],
                },
                SpellMode {
                    text: "Fight target Zombie an opponent controls",
                    targets: one(TargetRule::Filtered {
                        base: &TargetRule::opposing_permanent(0),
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
