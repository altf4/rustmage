pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(
            PlayerSet::DamagedPlayer,
            AmountValue::Fixed(2),
        )],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 3,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
