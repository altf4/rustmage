// Directly authored from the complete pinned Oracle and XMage sources; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Target creature gets -X/-0 until end of turn, where X is the number of cards in your graveyard.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
                    power: -1,
                    toughness: 0,
                }],
            },
            SpellMode {
                text: "Surveil 2.",
                targets: TargetPlan::NONE,
                program: &[Instruction::surveil(2)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
