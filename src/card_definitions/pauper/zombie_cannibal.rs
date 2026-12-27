pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: one(TargetRule::DamagedPlayerObject {
            zone: TargetZone::Graveyard,
            kinds: 0,
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::Exile],
    }],
    ..CardRules::EMPTY
};
