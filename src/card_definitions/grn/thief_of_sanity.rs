pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectPlayerLibraryFaceDownCast {
            player: PlayerSet::DamagedPlayer,
            look: 3,
        }],
    }],

    ..CardRules::EMPTY
};
