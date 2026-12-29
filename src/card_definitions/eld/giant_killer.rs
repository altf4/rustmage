pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Giant Killer // Chop Down"),
        adventure_spell: Some(Card::from_catalogue_id(10369)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
