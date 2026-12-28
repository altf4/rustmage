// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a Citizen token",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card::from_catalogue_id(7240), 1)],
            },
            SpellMode {
                text: "Create a Treasure token",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
