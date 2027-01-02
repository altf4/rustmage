pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::kinds(ENCHANTMENT_KIND)),
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::from_catalogue_id(5332),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::MayAttachEnteringAuraToRememberedEntrant,
        ],
    )],
    ..CardRules::EMPTY
};
