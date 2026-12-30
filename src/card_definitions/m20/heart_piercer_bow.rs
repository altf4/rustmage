pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(1))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedAttacks,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
