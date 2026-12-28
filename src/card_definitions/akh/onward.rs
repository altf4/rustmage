// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrowScaled {
            subject: Subject::Targets,
            amount: AmountValue::TargetCreaturePower,
            power: 1,
            toughness: 0,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17686)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
