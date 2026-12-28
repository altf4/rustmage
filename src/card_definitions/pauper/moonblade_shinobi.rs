pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(15995),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 2,
        colored: [0, 1, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
