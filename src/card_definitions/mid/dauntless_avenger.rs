pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 2,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::ReturnTargetTappedAttacking],
    }],
    ..CardRules::EMPTY
};
