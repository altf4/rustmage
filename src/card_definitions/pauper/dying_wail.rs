pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::Discard(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    }],

    ..CardRules::EMPTY
};
