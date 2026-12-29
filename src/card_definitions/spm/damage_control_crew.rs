pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Repair",
                targets: one(TargetRule::Object(ObjectTarget {
                    min_mana: 4,
                    ..ObjectTarget::YOUR_GRAVEYARD
                })),
                program: &[Instruction::RETURN_TO_HAND],
            },
            SpellMode {
                text: "Impound",
                targets: one(object(16 | 32)),
                program: &[Instruction::EXILE],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
