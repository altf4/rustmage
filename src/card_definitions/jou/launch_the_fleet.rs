pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5318),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    )],
    extras: &CardExtras {
        additional_target_mana: Some(generic(1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
