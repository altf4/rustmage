// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(1, TargetRelation::Any)),
        program: &[
            Instruction::May { skip: 2 },
            Instruction::Exile,
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
