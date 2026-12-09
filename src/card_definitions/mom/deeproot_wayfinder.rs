// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrBattle,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Surveil(1),
            Instruction::May { skip: 1 },
            Instruction::ChooseOwnGraveyardLandReturn { tapped: true },
        ],
    }],
    ..CardRules::EMPTY
};
