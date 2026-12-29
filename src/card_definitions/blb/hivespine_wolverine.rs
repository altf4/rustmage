// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on target creature you control.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "This creature fights target creature token.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Token,
                }),
                program: &[Instruction::FightSource],
            },
            SpellMode {
                text: "Destroy target artifact or enchantment.",
                targets: one(object(16 | 32)),
                program: &[Instruction::DESTROY],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
