pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileCreatureDamagedBySource),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
