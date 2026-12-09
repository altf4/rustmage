// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Gain haste this turn",
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::HASTE,
                }],
            },
            SpellMode {
                text: "Destroy an artifact or enchantment",
                targets: one(object(16 | 32)),
                program: &[Instruction::Destroy],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
