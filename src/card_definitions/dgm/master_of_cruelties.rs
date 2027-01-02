pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CanAttackOnlyAlone],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksPlayerAndIsUnblocked,
        &[
            Instruction::SetPlayersLife {
                players: PlayerSet::EventPlayer,
                value: ResolvedStatValue::Fixed(1),
            },
            Instruction::AssignNoCombatDamageThisCombat(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
