pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::DamagedPlayerObject {
                zone: TargetZone::Graveyard,
                kinds: 0,
            },
            min: 0,
            max: 2,
        }),
        program: &[Instruction::ExileGraveTargets],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 0,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
