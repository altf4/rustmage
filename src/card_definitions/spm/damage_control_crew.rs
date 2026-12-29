pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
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
                targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
                program: &[Instruction::EXILE],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
