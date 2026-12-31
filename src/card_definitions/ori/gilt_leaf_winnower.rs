// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Elf"),
            },
            predicate: &TargetPredicate::UnequalPowerAndToughness,
        }),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
