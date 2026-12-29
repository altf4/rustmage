// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target noncreature, nonland permanent.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::NONLAND_PERMANENT,
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                }),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "You gain 4 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(4)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
