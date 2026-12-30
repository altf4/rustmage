// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card::from_catalogue_id(5329),
        1,
    )])],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
