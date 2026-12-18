pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Destroy target artifact.",
                targets: one(object(16)),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "This creature gains haste until end of turn.",
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::HASTE,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
