pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 1,
        colored: [0, 1, 0, 0, 0, 0],
    })],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(&["Ninja", "Rogue"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5302),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
