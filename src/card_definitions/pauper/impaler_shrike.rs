pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 2 },
            Instruction::SacrificeSourceOrSkip { skip: 1 },
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    }],
    ..CardRules::EMPTY
};
