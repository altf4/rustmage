pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 2 },
            Instruction::SacrificeSourceOrSkip { skip: 1 },
            Instruction::damage_players(PlayerSet::DamagedPlayer, 3),
        ],
    }],
    ..CardRules::EMPTY
};
