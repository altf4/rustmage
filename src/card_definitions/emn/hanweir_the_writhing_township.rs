pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 4),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacks,
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(15992),
            amount: AmountValue::Fixed(2),
            tapped: true,
        }],
    )],
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
