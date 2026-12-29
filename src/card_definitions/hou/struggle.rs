// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter::controlled(LAND_KIND)),
        ))],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17514)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
