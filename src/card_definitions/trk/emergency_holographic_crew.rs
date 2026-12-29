// Pinned XMage: the entry trigger chooses targeted Spacecraft recovery or surveil.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Return target Spacecraft card from your graveyard to your hand.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Subtype("Spacecraft"),
                }),
                program: &[Instruction::RETURN_TO_HAND],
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
