pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::SourcePower { color: 4 },
    )])],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6963)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
