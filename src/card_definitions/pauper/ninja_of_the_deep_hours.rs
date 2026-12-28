pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::May { skip: 1 }, Instruction::draw(1)],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 1,
        colored: [0, 1, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
