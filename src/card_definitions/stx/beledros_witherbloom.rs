pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_UPKEEP,
        &[Instruction::create_tokens(Card::from_catalogue_id(8985), 1)],
    )],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                life: 10,
                ..ActivationCost::ZERO
            },
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_LANDS,
                BattlefieldGroupEffect::UNTAP,
            )],
        )
    }],
    ..CardRules::EMPTY
};
