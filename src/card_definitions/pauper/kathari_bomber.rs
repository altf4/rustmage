pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokens {
                token: Card(5324),
                amount: 2,
                tapped: false,
            },
            Instruction::SacrificeSourceByController,
        ],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 3,
        colored: [0, 0, 1, 1, 0, 0],
    })],
    ..CardRules::EMPTY
};
