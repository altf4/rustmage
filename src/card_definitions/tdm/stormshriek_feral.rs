pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    extras: &CardExtras {
        adventure_identity: Some("Stormshriek Feral // Flush Out"),
        omen_spell: Some(Card(5233)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
