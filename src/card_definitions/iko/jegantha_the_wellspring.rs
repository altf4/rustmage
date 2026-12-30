pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Fixed([1, 1, 1, 1, 1, 0]),
            quality: &ManaQuality::restricted(ManaRestriction::Nongeneric),
        },
    )])],
    extras: &CardExtras {
        companion: Some(CompanionCondition::UniqueManaSymbols),
        cost_alternatives: &[ManaCost::with_symbols(4, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
