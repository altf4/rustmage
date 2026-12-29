pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            amount: AmountValue::Stat(StatValue::ControlledModifiedCreatures),
            maximum: None,
        }),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
